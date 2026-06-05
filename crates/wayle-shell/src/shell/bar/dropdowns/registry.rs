use std::{
    any::Any,
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gtk::prelude::*;
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use relm4::{gtk, prelude::*};
use tracing::{debug, warn};
use wayle_config::{ClickAction, schemas::bar::Location};
use wayle_widgets::prelude::{BarButton, BarButtonInput};

use super::DismissOverlay;
use crate::{
    process,
    services::shell_ipc::DropdownCommandKind,
    shell::services::ShellServices,
};

/// Returns `value` unchanged, logging at debug if it is `None`.
///
/// Use inside dropdown factories that gate on a service dependency: instead of
/// returning `None` silently, the helper records which dropdown failed and the
/// service it was waiting on, so the dispatch-site catch-all has the cause
/// already in the log before it runs.
pub(crate) fn require_service<T>(
    dropdown: &'static str,
    service: &'static str,
    value: Option<T>,
) -> Option<T> {
    if value.is_none() {
        debug!(
            dropdown,
            service, "service unavailable, dropdown disabled on this system"
        );
    }
    value
}

/// Shared dropdown instance for a dropdown name.
///
/// Reuse keeps dropdown state consistent across modules that reference the same
/// dropdown and avoids rebuilding the same component repeatedly.
pub(crate) struct DropdownInstance {
    popover: gtk::Popover,
    _controller: Box<dyn Any>,
    thaw_target: Rc<Cell<Option<relm4::Sender<BarButtonInput>>>>,
}

impl DropdownInstance {
    pub(crate) fn new(popover: gtk::Popover, controller: Box<dyn Any>) -> Self {
        let thaw_target: Rc<Cell<Option<relm4::Sender<BarButtonInput>>>> = Rc::default();

        popover.connect_map(|popover| {
            debug!(
                width = popover.width(),
                height = popover.height(),
                autohide = popover.is_autohide(),
                classes = ?popover.css_classes(),
                "popover mapped"
            );
        });

        let thaw = thaw_target.clone();
        popover.connect_closed(move |popover| {
            debug!(
                width = popover.width(),
                height = popover.height(),
                autohide = popover.is_autohide(),
                classes = ?popover.css_classes(),
                "popover closed"
            );
            let frozen_sender = thaw.take();

            if let Some(sender) = &frozen_sender {
                sender.emit(BarButtonInput::ThawSize);
            }

            if frozen_sender.is_some()
                && let Some(parent) = popover.parent()
            {
                parent.set_size_request(-1, -1);
            }

            set_bar_keyboard_mode(popover, KeyboardMode::None);
        });

        Self {
            popover,
            _controller: controller,
            thaw_target,
        }
    }

    /// Toggles popover visibility for the given bar button.
    ///
    /// If the popover is already open for this button, it closes; otherwise it
    /// opens anchored to the current button. Margins are applied from the
    /// registry so individual dropdowns never handle positioning.
    fn toggle_for(&self, bar_button: &Controller<BarButton>, style: DropdownStyle) {
        let widget = bar_button.widget();
        let widget_ref = widget.upcast_ref::<gtk::Widget>();
        let visible = self.popover.is_visible();
        let same_parent = self.popover.parent().as_ref() == Some(widget_ref);

        debug!(
            visible,
            same_parent,
            has_parent = self.popover.parent().is_some(),
            classes = ?self.popover.css_classes(),
            "toggle_for"
        );

        if visible && same_parent {
            self.popover.popdown();
            return;
        }

        if visible {
            self.reparent_and_show(bar_button, style);
            return;
        }

        self.ensure_parent(widget_ref);
        self.freeze_and_show(bar_button, style);
    }

    /// Closes the popover if it is currently visible.
    fn hide(&self) {
        if self.popover.is_visible() {
            self.popover.popdown();
        }
    }

    /// Toggles popover visibility anchored to an arbitrary widget.
    ///
    /// Unlike `toggle_for`, this does not freeze/thaw a `BarButton` or lock
    /// parent size.
    fn toggle_for_widget(&self, widget: &impl IsA<gtk::Widget>, style: DropdownStyle) {
        let widget_ref = widget.upcast_ref::<gtk::Widget>();
        let same_parent = self.popover.parent().as_ref() == Some(widget_ref);

        if self.popover.is_visible() && same_parent {
            self.popover.popdown();
            return;
        }

        self.ensure_parent(widget_ref);
        self.show_for_widget(style);
    }

    /// Opens the popover anchored to an arbitrary widget. No-op if already
    /// open at this anchor.
    fn show_for_arbitrary_widget(&self, widget: &impl IsA<gtk::Widget>, style: DropdownStyle) {
        let widget_ref = widget.upcast_ref::<gtk::Widget>();
        let same_parent = self.popover.parent().as_ref() == Some(widget_ref);

        if self.popover.is_visible() && same_parent {
            return;
        }

        self.ensure_parent(widget_ref);
        self.show_for_widget(style);
    }

    fn show_for_widget(&self, style: DropdownStyle) {
        self.apply_position();
        self.apply_margins(style.margins);
        self.apply_style(&style);
        set_bar_keyboard_mode(&self.popover, keyboard_mode_for(style.autohide));
        debug!(
            classes = ?self.popover.css_classes(),
            autohide = self.popover.is_autohide(),
            parent_size = ?self.popover.parent().map(|p| (p.width(), p.height())),
            "popup (widget path)"
        );
        self.popover.popup();
    }

    fn reparent_and_show(&self, bar_button: &Controller<BarButton>, style: DropdownStyle) {
        if let Some(sender) = self.thaw_target.take() {
            sender.emit(BarButtonInput::ThawSize);
        }
        self.ensure_parent(bar_button.widget().upcast_ref());
        self.freeze_and_show(bar_button, style);
    }

    fn ensure_parent(&self, target: &gtk::Widget) {
        if self.popover.parent().as_ref() == Some(target) {
            return;
        }
        if self.popover.parent().is_some() {
            self.popover.unparent();
        }
        self.popover.set_parent(target);

        let popover = self.popover.downgrade();
        target.connect_destroy(move |destroyed| {
            let Some(popover) = popover.upgrade() else {
                return;
            };
            if popover.parent().as_ref() == Some(destroyed) {
                popover.unparent();
            }
        });
    }

    fn freeze_and_show(&self, bar_button: &Controller<BarButton>, style: DropdownStyle) {
        if style.freeze_label {
            self.thaw_target.set(Some(bar_button.sender().clone()));
            bar_button.emit(BarButtonInput::FreezeSize);
            self.lock_parent_size();
        }

        self.apply_position();
        self.apply_margins(style.margins);
        self.apply_style(&style);
        set_bar_keyboard_mode(&self.popover, keyboard_mode_for(style.autohide));
        debug!(
            classes = ?self.popover.css_classes(),
            autohide = self.popover.is_autohide(),
            parent_size = ?self.popover.parent().map(|p| (p.width(), p.height())),
            "popup (button path)"
        );
        self.popover.popup();
    }

    fn apply_style(&self, style: &DropdownStyle) {
        self.popover.set_opacity(style.opacity);
        self.popover.set_autohide(style.autohide);
        if style.shadow_enabled {
            self.popover.add_css_class("shadow");
        } else {
            self.popover.remove_css_class("shadow");
        }
    }

    fn apply_position(&self) {
        let Some(parent) = self.popover.parent() else {
            return;
        };
        let position = Self::detect_popover_position(&parent);
        self.popover.set_position(position);

        for class in &[
            "position-top",
            "position-bottom",
            "position-left",
            "position-right",
        ] {
            self.popover.remove_css_class(class);
        }
        let class = match position {
            gtk::PositionType::Top => "position-top",
            gtk::PositionType::Bottom => "position-bottom",
            gtk::PositionType::Left => "position-left",
            gtk::PositionType::Right => "position-right",
            _ => "position-bottom",
        };
        self.popover.add_css_class(class);
    }

    fn apply_margins(&self, margins: DropdownMargins) {
        let Some(child) = self.popover.child() else {
            return;
        };
        child.set_margin_top(margins.top);
        child.set_margin_bottom(margins.bottom);
        child.set_margin_start(margins.start);
        child.set_margin_end(margins.end);
    }

    fn lock_parent_size(&self) {
        let Some(parent) = self.popover.parent() else {
            return;
        };
        parent.set_size_request(parent.width(), parent.height());
    }

    fn detect_popover_position(widget: &gtk::Widget) -> gtk::PositionType {
        let Some(window) = widget.root().and_then(|r| r.downcast::<gtk::Window>().ok()) else {
            return gtk::PositionType::Bottom;
        };

        if window.has_css_class("bottom") {
            gtk::PositionType::Top
        } else if window.has_css_class("left") {
            gtk::PositionType::Right
        } else if window.has_css_class("right") {
            gtk::PositionType::Left
        } else {
            gtk::PositionType::Bottom
        }
    }

    /// Wires the dismiss overlay's show/hide to this popover's
    /// map/closed signals so the click-eating overlay is constructed
    /// while the dropdown is visible and torn down when it goes away.
    /// Called once when the instance is cached, only when the registry
    /// is using the manual dismissal path (no overlay otherwise).
    fn bind_overlay(&self, overlay: &Rc<DismissOverlay>) {
        let on_map = overlay.clone();
        self.popover.connect_map(move |_| {
            on_map.show();
        });
        let on_close = overlay.clone();
        self.popover.connect_closed(move |_| {
            on_close.hide();
        });
    }
}

impl Drop for DropdownInstance {
    fn drop(&mut self) {
        if self.popover.parent().is_some() {
            self.popover.unparent();
        }
    }
}

struct DropdownStyle {
    margins: DropdownMargins,
    opacity: f64,
    shadow_enabled: bool,
    autohide: bool,
    freeze_label: bool,
}

const REM_PX: f32 = 16.0;

/// Pixel margins applied to dropdown containers.
///
/// Values are rounded to whole pixels so popover content stays visually crisp.
/// The bar-facing edge gets a smaller gap; the opposite edge and sides get
/// standard content padding.
#[derive(Debug, Clone, Copy)]
struct DropdownMargins {
    top: i32,
    bottom: i32,
    start: i32,
    end: i32,
}

impl DropdownMargins {
    const GAP_REM: f32 = 0.275;
    const CONTENT_REM: f32 = 1.0;

    fn new(scale: f32, location: Location) -> Self {
        let gap = Self::round(Self::GAP_REM, scale);
        let content = Self::round(Self::CONTENT_REM, scale);

        match location {
            Location::Top => Self {
                top: gap,
                bottom: content,
                start: content,
                end: content,
            },
            Location::Bottom => Self {
                top: content,
                bottom: gap,
                start: content,
                end: content,
            },
            Location::Left => Self {
                top: content,
                bottom: content,
                start: gap,
                end: content,
            },
            Location::Right => Self {
                top: content,
                bottom: content,
                start: content,
                end: gap,
            },
        }
    }

    fn round(rem: f32, scale: f32) -> i32 {
        (rem * REM_PX * scale).round() as i32
    }
}

/// Factory trait for creating dropdown component instances.
pub(crate) trait DropdownFactory {
    /// Creates a dropdown component, returning `None` if required services are unavailable.
    fn create(services: &ShellServices) -> Option<DropdownInstance>;
}

/// Cache of dropdown instances keyed by dropdown name.
///
/// Dropdowns are created lazily on first use and reused afterward so repeated
/// interactions resolve to the same logical dropdown instance.
pub(crate) struct DropdownRegistry {
    services: ShellServices,
    cache: RefCell<HashMap<String, Rc<DropdownInstance>>>,
    /// `Some` when running on the manual dismissal path (autohide off),
    /// `None` when GTK's autohide grab is doing the work.
    overlay: Option<Rc<DismissOverlay>>,
}

impl DropdownRegistry {
    pub(crate) fn new(services: &ShellServices, overlay: Option<Rc<DismissOverlay>>) -> Self {
        Self {
            services: services.clone(),
            cache: RefCell::default(),
            overlay,
        }
    }

    /// Updates autohide on all cached dropdown popovers.
    pub(crate) fn set_all_autohide(&self, autohide: bool) {
        for instance in self.cache.borrow().values() {
            instance.popover.set_autohide(autohide);
        }
    }

    /// Closes every cached popover that is currently visible.
    ///
    /// Used by the bar's Escape handler and the click-on-empty-bar handler
    /// to dismiss dropdowns when GTK's autohide grab is disabled.
    /// See <https://github.com/wmww/gtk4-layer-shell/issues/19> for the
    /// underlying autohide / layer-shell focus conflict.
    pub(crate) fn close_visible(&self) -> bool {
        self.close_visible_inner(None)
    }

    /// Closes every cached popover except `keep` if it is currently visible.
    ///
    /// Used right before opening or toggling a dropdown so at most one
    /// dropdown is open at a time. The `keep` entry is left untouched so
    /// the immediately following `toggle_for` call can read its true
    /// visibility (otherwise toggling-closed would race with the close).
    pub(crate) fn close_visible_except(&self, keep: &str) -> bool {
        self.close_visible_inner(Some(keep))
    }

    fn close_visible_inner(&self, keep: Option<&str>) -> bool {
        let mut closed = false;
        for (name, instance) in self.cache.borrow().iter() {
            if Some(name.as_str()) == keep {
                continue;
            }
            if instance.popover.is_visible() {
                instance.popover.popdown();
                closed = true;
            }
        }
        closed
    }

    pub(crate) fn warm_all(&self) {
        for name in super::DROPDOWN_NAMES {
            let _ = self.get_or_create(name);
        }
    }

    #[allow(clippy::cognitive_complexity)]
    pub(crate) fn get_or_create(&self, name: &str) -> Option<Rc<DropdownInstance>> {
        let mut cache = self.cache.borrow_mut();
        if let Some(instance) = cache.get(name) {
            debug!(dropdown = name, "cache hit");
            return Some(instance.clone());
        }

        debug!(dropdown = name, "creating dropdown");
        let Some(raw) = super::create(name, &self.services) else {
            debug!(
                dropdown = name,
                "no instance created (factory declined, usually due to a missing service or dependency \
                 -- see preceding debug log from the factory for the specific cause)"
            );
            return None;
        };
        if let Some(overlay) = self.overlay.as_ref() {
            raw.bind_overlay(overlay);
        }
        let instance = Rc::new(raw);
        cache.insert(name.to_owned(), instance.clone());
        debug!(dropdown = name, "dropdown cached");
        Some(instance)
    }
}

/// Dispatches a click action: toggles dropdown, runs shell command, or no-ops.
pub(crate) fn dispatch_click(
    action: &ClickAction,
    registry: &DropdownRegistry,
    bar_button: &Controller<BarButton>,
) {
    dispatch_action(action, registry, |dropdown, style| {
        dropdown.toggle_for(bar_button, style);
    });
}

/// Dispatches a click action anchored to an arbitrary widget instead of a `BarButton`.
pub(crate) fn dispatch_click_widget(
    action: &ClickAction,
    registry: &DropdownRegistry,
    widget: &impl IsA<gtk::Widget>,
) {
    dispatch_action(action, registry, |dropdown, style| {
        dropdown.toggle_for_widget(widget, style);
    });
}

/// Invokes a CLI dropdown command against the given anchor widget.
///
/// `from_bar_button` distinguishes the bar-button path (with freeze-label
/// support) from the arbitrary-widget path (used for fallback anchors).
pub(crate) fn invoke_for_widget(
    registry: &DropdownRegistry,
    name: &str,
    widget: &gtk::Widget,
    kind: DropdownCommandKind,
) {
    let Some(dropdown) = registry.get_or_create(name) else {
        warn!(
            dropdown = %name,
            "CLI dropdown command dropped: no dropdown available (dropdown is either unregistered \
             or its backing service is unavailable on this system)"
        );
        return;
    };

    let style = dropdown_style(registry);
    match kind {
        DropdownCommandKind::Show => {
            registry.close_visible_except(name);
            dropdown.show_for_arbitrary_widget(widget, style);
        }
        DropdownCommandKind::Toggle => {
            registry.close_visible_except(name);
            dropdown.toggle_for_widget(widget, style);
        }
        DropdownCommandKind::Hide => dropdown.hide(),
    }
}

#[allow(clippy::cognitive_complexity)]
fn dispatch_action(
    action: &ClickAction,
    registry: &DropdownRegistry,
    toggle: impl FnOnce(&DropdownInstance, DropdownStyle),
) {
    match action {
        ClickAction::Dropdown(name) => {
            debug!(dropdown = %name, "click: dropdown");
            if let Some(dropdown) = registry.get_or_create(name) {
                registry.close_visible_except(name);
                let style = dropdown_style(registry);
                toggle(&dropdown, style);
            } else {
                warn!(
                    dropdown = %name,
                    "click dropped: no dropdown available (dropdown is either unregistered or its \
                     backing service is unavailable on this system)"
                );
            }
        }
        ClickAction::Shell(cmd) => {
            debug!(command = %cmd, "click: shell");
            process::run_if_set(cmd);
        }
        ClickAction::None => debug!("click: none"),
    }
}

fn set_bar_keyboard_mode(popover: &gtk::Popover, mode: KeyboardMode) {
    let Some(parent) = popover.parent() else {
        return;
    };

    let Some(window) = parent
        .root()
        .and_then(|root| root.downcast::<gtk::Window>().ok())
    else {
        return;
    };

    window.set_keyboard_mode(mode);
}

/// Bar-surface keyboard mode for the given autohide setting.
///
/// `autohide = true` uses GTK's native popover grab, which routes
/// keyboard focus through the `xdg_popup`; the bar surface only needs
/// `OnDemand`. `autohide = false` means we drive dismissal manually and
/// the bar surface itself must hold keyboard focus while a dropdown is
/// open, otherwise sway never transfers focus from the popup click back
/// to the bar surface and text input leaks.
fn keyboard_mode_for(autohide: bool) -> KeyboardMode {
    if autohide {
        KeyboardMode::OnDemand
    } else {
        KeyboardMode::Exclusive
    }
}

fn dropdown_style(registry: &DropdownRegistry) -> DropdownStyle {
    let config = registry.services.config.config();
    let bar = &config.bar;
    let scale = bar.scale.get().value();
    DropdownStyle {
        margins: DropdownMargins::new(scale, bar.location.get()),
        opacity: f64::from(bar.dropdown_opacity.get().value()) / 100.0,
        shadow_enabled: bar.dropdown_shadow.get(),
        autohide: super::effective_dropdown_autohide(&bar.dropdown_autohide),
        freeze_label: bar.dropdown_freeze_label.get(),
    }
}
