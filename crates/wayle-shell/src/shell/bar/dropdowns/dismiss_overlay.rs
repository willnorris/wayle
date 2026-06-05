//! Click-eating layer-shell window used to dismiss dropdowns.
//!
//! While a dropdown is open we construct a fullscreen layer-shell surface
//! on `Top` over the rest of the screen, and destroy it when the dropdown
//! closes. The bar reserves its area with an exclusive zone so the
//! overlay is positioned in the remaining region (it doesn't cover the
//! bar). Dropdown popovers are xdg_popups parented to the bar's surface
//! and render above the overlay, so clicks on the dropdown content reach
//! the popover normally. Clicks anywhere else -- apps, the desktop,
//! other monitors -- land on the overlay, which closes the dropdown.
//!
//! The overlay lives only while a dropdown is open. No surface means no
//! input interception when nothing needs dismissing.
//!
//! Trade-off: the dismissal click is consumed by the overlay; it does
//! not pass through to whatever the user thought they were clicking on.
//! This matches the behaviour of GTK's own autohide grab and of native
//! menu dismissal on most desktops.
//!
//! Two non-obvious workarounds are load-bearing:
//!
//! - `default_size` is set to the monitor's geometry. GTK refuses to
//!   request a window size larger than `default_size` even with all four
//!   layer-shell anchors set; we have to ask for the screen up front.
//! - `set_opacity(0.0)` short-circuits both rendering and pointer-pick in
//!   GTK4, so we use the smallest non-zero opacity (0.01) that keeps a
//!   buffer committed and the surface pickable.

use std::{cell::RefCell, rc::Rc};

use gtk::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use relm4::gtk;
use tracing::debug;

type DismissHandler = Rc<dyn Fn() + 'static>;

pub(crate) struct DismissOverlay {
    monitor: gtk::gdk::Monitor,
    handler: RefCell<Option<DismissHandler>>,
    current: RefCell<Option<gtk::Window>>,
}

impl DismissOverlay {
    pub(crate) fn new(monitor: &gtk::gdk::Monitor) -> Rc<Self> {
        Rc::new(Self {
            monitor: monitor.clone(),
            handler: RefCell::new(None),
            current: RefCell::new(None),
        })
    }

    /// Records the click handler used by any overlay we subsequently
    /// create. Replacing an existing handler is allowed and only affects
    /// future overlays; the live one keeps the closure it was built with.
    pub(crate) fn on_dismiss(&self, f: impl Fn() + 'static) {
        *self.handler.borrow_mut() = Some(Rc::new(f));
    }

    /// Constructs and presents a fresh overlay surface. No-op if one is
    /// already live.
    pub(crate) fn show(&self) {
        if self.current.borrow().is_some() {
            return;
        }
        debug!("dismiss overlay show");

        let window = build_overlay_window(&self.monitor);
        if let Some(handler) = self.handler.borrow().as_ref() {
            let handler = handler.clone();
            let gesture = gtk::GestureClick::new();
            gesture.set_button(0);
            gesture.connect_pressed(move |_, _, _, _| {
                handler();
            });
            window.add_controller(gesture);
        }
        window.present();
        *self.current.borrow_mut() = Some(window);
    }

    /// Destroys the live overlay surface. No-op if there isn't one.
    pub(crate) fn hide(&self) {
        let Some(window) = self.current.borrow_mut().take() else {
            return;
        };
        debug!("dismiss overlay hide");
        window.destroy();
    }
}

fn build_overlay_window(monitor: &gtk::gdk::Monitor) -> gtk::Window {
    let geom = monitor.geometry();
    let window = gtk::Window::builder()
        .default_width(geom.width())
        .default_height(geom.height())
        .decorated(false)
        .resizable(false)
        .build();

    let child = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    child.set_hexpand(true);
    child.set_vexpand(true);
    window.set_child(Some(&child));

    window.init_layer_shell();
    window.set_layer(Layer::Top);
    window.set_namespace(Some("wayle-dropdown-dismiss"));
    window.set_monitor(Some(monitor));
    window.set_keyboard_mode(KeyboardMode::None);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Bottom, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_exclusive_zone(0);
    window.set_opacity(0.01);

    window
}
