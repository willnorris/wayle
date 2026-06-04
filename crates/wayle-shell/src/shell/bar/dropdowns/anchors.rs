//! Cross-bar registry of dropdown anchor widgets.
//!
//! Bar buttons configured to open dropdowns register themselves here so the
//! CLI dropdown command can find an anchor widget without rebuilding any of
//! the existing click-dispatch wiring.

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
};

use gtk::{glib, prelude::*};
use relm4::gtk;
use tracing::debug;
use wayle_config::ClickAction;

use super::registry::DropdownRegistry;

/// Per-bar anchor state. Held on the GTK thread only.
struct BarAnchors {
    registry: Rc<DropdownRegistry>,
    /// Anchor widgets per dropdown name. Widgets are stored as weak refs so
    /// destroyed buttons don't keep this map populated.
    anchors: HashMap<String, Vec<glib::WeakRef<gtk::Widget>>>,
    /// Fallback anchor (typically a 1×1 end-marker on the bar's right edge).
    fallback: glib::WeakRef<gtk::Widget>,
}

/// Resolved target for a dropdown CLI command.
pub(crate) struct DropdownTarget {
    pub(crate) registry: Rc<DropdownRegistry>,
    pub(crate) widget: gtk::Widget,
    pub(crate) kind: TargetKind,
}

/// Why a particular widget was chosen as the anchor.
#[derive(Debug, Clone, Copy)]
pub(crate) enum TargetKind {
    /// A module configured with this dropdown as a click action.
    Configured,
    /// The bar's right-edge fallback marker (no module is configured).
    Fallback,
}

/// Shared anchor registry for the CLI dropdown command.
///
/// Lives on the GTK thread and is shared between bars via `Rc`. Bars register
/// themselves on creation and unregister on monitor disconnect; modules
/// register their bar buttons under any dropdown names they're configured to
/// open.
#[derive(Default)]
pub(crate) struct DropdownAnchorRegistry {
    bars: RefCell<HashMap<String, BarAnchors>>,
}

impl DropdownAnchorRegistry {
    pub(crate) fn new() -> Rc<Self> {
        Rc::new(Self::default())
    }

    /// Registers a bar's dropdown registry and right-edge fallback widget.
    pub(crate) fn register_bar(
        &self,
        connector: &str,
        registry: Rc<DropdownRegistry>,
        fallback: &gtk::Widget,
    ) {
        let weak = glib::WeakRef::new();
        weak.set(Some(fallback));

        self.bars.borrow_mut().insert(
            connector.to_owned(),
            BarAnchors {
                registry,
                anchors: HashMap::new(),
                fallback: weak,
            },
        );
        debug!(connector, "registered bar for dropdown anchors");
    }

    /// Removes a bar's registration. Called when the bar's monitor disconnects.
    pub(crate) fn unregister_bar(&self, connector: &str) {
        self.bars.borrow_mut().remove(connector);
        debug!(connector, "unregistered bar for dropdown anchors");
    }

    /// Records `widget` as an anchor for `dropdown` on `connector`. Idempotent
    /// for repeated calls with the same widget.
    pub(crate) fn register_anchor(
        &self,
        connector: &str,
        dropdown: &str,
        widget: &impl IsA<gtk::Widget>,
    ) {
        let mut bars = self.bars.borrow_mut();
        let Some(bar) = bars.get_mut(connector) else {
            debug!(
                connector,
                dropdown,
                "dropping anchor registration: bar not registered yet"
            );
            return;
        };

        let widget_ref = widget.upcast_ref::<gtk::Widget>();
        let entries = bar.anchors.entry(dropdown.to_owned()).or_default();
        entries.retain(|w| {
            let alive = w.upgrade().is_some();
            let is_same = w.upgrade().as_ref() == Some(widget_ref);
            alive && !is_same
        });

        let weak = glib::WeakRef::new();
        weak.set(Some(widget_ref));
        entries.push(weak);
        debug!(connector, dropdown, "registered dropdown anchor");
    }

    /// Convenience: registers `widget` for every `Dropdown(name)` variant in
    /// `actions`. Other variants are ignored.
    pub(crate) fn register_action_anchors(
        &self,
        connector: &str,
        widget: &impl IsA<gtk::Widget>,
        actions: &[ClickAction],
    ) {
        for action in actions {
            if let ClickAction::Dropdown(name) = action {
                self.register_anchor(connector, name, widget);
            }
        }
    }

    /// Picks the best target for a CLI dropdown command.
    ///
    /// Priority:
    /// 1. `monitor_hint` (if non-empty) — must have an anchor or fallback.
    /// 2. `focused` connector with a configured anchor for `dropdown`.
    /// 3. First connector in `connector_order` with a configured anchor.
    /// 4. Fallback to the right-edge marker on whichever bar matches the hint
    ///    or focus, or otherwise the first connector in `connector_order` that
    ///    has a usable fallback.
    pub(crate) fn pick_target(
        &self,
        monitor_hint: &str,
        focused: Option<&str>,
        dropdown: &str,
        connector_order: &[String],
        hidden_bars: &dyn Fn(&str) -> bool,
    ) -> Option<DropdownTarget> {
        let bars = self.bars.borrow();

        let probe = |connector: &str| -> Option<(Rc<DropdownRegistry>, gtk::Widget)> {
            let bar = bars.get(connector)?;
            let widget = bar
                .anchors
                .get(dropdown)?
                .iter()
                .find_map(glib::WeakRef::upgrade)?;
            Some((bar.registry.clone(), widget))
        };

        let probe_fallback = |connector: &str| -> Option<(Rc<DropdownRegistry>, gtk::Widget)> {
            if hidden_bars(connector) {
                return None;
            }
            let bar = bars.get(connector)?;
            let widget = bar.fallback.upgrade()?;
            Some((bar.registry.clone(), widget))
        };

        if !monitor_hint.is_empty() {
            if let Some((registry, widget)) = probe(monitor_hint) {
                return Some(DropdownTarget {
                    registry,
                    widget,
                    kind: TargetKind::Configured,
                });
            }
            if let Some((registry, widget)) = probe_fallback(monitor_hint) {
                return Some(DropdownTarget {
                    registry,
                    widget,
                    kind: TargetKind::Fallback,
                });
            }
            return None;
        }

        if let Some(connector) = focused
            && let Some((registry, widget)) = probe(connector)
        {
            return Some(DropdownTarget {
                registry,
                widget,
                kind: TargetKind::Configured,
            });
        }

        for connector in connector_order {
            if let Some((registry, widget)) = probe(connector) {
                return Some(DropdownTarget {
                    registry,
                    widget,
                    kind: TargetKind::Configured,
                });
            }
        }

        if let Some(connector) = focused
            && let Some((registry, widget)) = probe_fallback(connector)
        {
            return Some(DropdownTarget {
                registry,
                widget,
                kind: TargetKind::Fallback,
            });
        }

        for connector in connector_order {
            if let Some((registry, widget)) = probe_fallback(connector) {
                return Some(DropdownTarget {
                    registry,
                    widget,
                    kind: TargetKind::Fallback,
                });
            }
        }

        None
    }
}
