pub(crate) mod dropdowns;
mod factory;
pub(crate) mod icons;
mod methods;
mod modules;
mod styling;
pub(crate) mod watchers;

use std::rc::Rc;

use factory::*;
use gtk::prelude::*;
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use relm4::{factory::FactoryVecDeque, gtk, gtk::gdk, prelude::*};
use wayle_config::{ConfigProperty, schemas::bar::BarLayout};
use wayle_widgets::{prelude::BarSettings, styling::InlineStyling};

use self::dropdowns::{
    DismissOverlay, DropdownAnchorRegistry, DropdownRegistry, effective_dropdown_autohide,
};
use crate::shell::{helpers::layer_shell::apply_layer, services::ShellServices};

pub(crate) struct Bar {
    settings: BarSettings,
    services: ShellServices,
    dropdowns: Rc<DropdownRegistry>,
    anchor_registry: Rc<DropdownAnchorRegistry>,
    connector: String,
    layout: BarLayout,
    css_provider: gtk::CssProvider,
    last_css: String,

    left: FactoryVecDeque<BarItemFactory>,
    center: FactoryVecDeque<BarItemFactory>,
    right: FactoryVecDeque<BarItemFactory>,
}

pub(crate) struct BarInit {
    pub(crate) monitor: gdk::Monitor,
    pub(crate) services: ShellServices,
    pub(crate) anchor_registry: Rc<DropdownAnchorRegistry>,
}

#[derive(Debug)]
pub(crate) enum BarCmd {
    LayoutLoaded(BarLayout),
    StyleChanged,
    DropdownAutohideChanged(bool),
    ExclusiveChanged(bool),
    LayerChanged,
}

#[relm4::component(pub(crate))]
impl Component for Bar {
    type Init = BarInit;
    type Input = ();
    type Output = ();
    type CommandOutput = BarCmd;

    view! {
        #[root]
        gtk::Window {
            set_decorated: false,
            add_css_class: "bar",
            set_size_request: (1, 1),

            #[name = "center_box"]
            gtk::CenterBox {
                #[wrap(Some)]
                #[name = "left_box"]
                set_start_widget = &gtk::Box {
                    add_css_class: "bar-section",
                    add_css_class: "bar-left",
                },

                #[wrap(Some)]
                #[name = "middle_box"]
                set_center_widget = &gtk::Box {
                    add_css_class: "bar-section",
                    add_css_class: "bar-center",
                },

                #[wrap(Some)]
                #[name = "right_box"]
                set_end_widget = &gtk::Box {
                    add_css_class: "bar-section",
                    add_css_class: "bar-right",
                },
            }
        }
    }

    #[allow(clippy::too_many_lines)]
    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let config = init.services.config.config();
        let location = config.bar.location.get();
        let inset_edge = config.bar.inset_edge.get().value();
        let inset_ends = config.bar.inset_ends.get().value();
        let is_floating = inset_edge > 0.0 || inset_ends > 0.0;

        let monitor_name = init.monitor.connector().map(|s| s.to_string());
        let connector = monitor_name
            .clone()
            .unwrap_or_else(|| "unknown".to_string());

        let ipc_state = init.services.shell_ipc.state();

        let visible_on_startup = {
            let layouts = config.bar.layout.get();
            let config_visible = watchers::layout::find_layout(&layouts, &connector)
                .is_some_and(|layout| layout.show);

            config_visible && !ipc_state.hidden_bars.get().contains(&connector)
        };

        let settings = BarSettings {
            variant: config.bar.button_variant.clone(),
            theme_provider: config.styling.theme_provider.clone(),
            border_location: config.bar.button_border_location.clone(),
            border_width: config.bar.button_border_width.clone(),
            icon_position: config.bar.button_icon_position.clone(),
            is_vertical: ConfigProperty::new(location.is_vertical()),
            scroll_sensitivity: 1.0,
            monitor_name,
        };

        root.init_layer_shell();
        apply_layer(&root, config.bar.layer.get(), &init.services.config);
        root.set_keyboard_mode(KeyboardMode::None);
        Self::apply_exclusive_zone(&root, config.bar.exclusive.get());
        root.set_monitor(Some(&init.monitor));
        Self::apply_anchors(&root, location);
        Self::apply_css_classes(&root, &init.monitor, location, is_floating);
        Self::suppress_alt_focus(&root);

        let window = root.clone();
        init.monitor.connect_invalidate(move |_| {
            window.destroy();
        });

        let left = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .detach();

        let center = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .detach();

        let right = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .detach();

        let css_provider = gtk::CssProvider::new();

        #[allow(deprecated)]
        root.style_context()
            .add_provider(&css_provider, gtk::STYLE_PROVIDER_PRIORITY_USER);

        watchers::layout::spawn(&sender, &init.monitor, &init.services.config, &ipc_state);
        watchers::dropdowns::spawn(&sender, &init.services.config);
        watchers::exclusive::spawn(&sender, &init.services.config);
        watchers::layer::spawn(&sender, &init.services.config);

        // Dropdown dismissal strategy depends on `bar.dropdown-autohide`:
        // GTK's autohide grab (true) vs. our manual dismissal path (false).
        // The manual path exists because the GTK grab uses an `xdg_popup`
        // grab that conflicts with `wlr-layer-shell` keyboard focus on
        // strict compositors (sway) and breaks text input inside dropdowns.
        // See https://github.com/wmww/gtk4-layer-shell/issues/19. The
        // effective default flips to `false` on sway; everywhere else stays
        // on GTK's native autohide unless the user opts out.
        let autohide = effective_dropdown_autohide(
            &init.services.config.config().bar.dropdown_autohide,
        );
        let overlay = if autohide {
            None
        } else {
            Some(DismissOverlay::new(&init.monitor))
        };
        let dropdowns = Rc::new(DropdownRegistry::new(&init.services, overlay.clone()));
        dropdowns.warm_all();

        if let Some(overlay) = overlay.as_ref() {
            // Click anywhere on the dismiss overlay closes any open dropdown.
            // Weak ref so the overlay's click closure doesn't keep the registry
            // alive past the bar's lifetime.
            let dropdowns_weak = Rc::downgrade(&dropdowns);
            overlay.on_dismiss(move || {
                if let Some(reg) = dropdowns_weak.upgrade() {
                    reg.close_visible();
                }
            });

            // Without GTK's autohide grab, dismissal has to be wired up
            // manually. Attach to the bar window so the event fires
            // regardless of which widget has focus -- focus stays on the
            // triggering bar button, not in the popover, so a popover-level
            // controller would never fire.
            let dropdowns_for_key = dropdowns.clone();
            let key_controller = gtk::EventControllerKey::new();
            key_controller.connect_key_pressed(move |_, key, _, _| {
                if key == gdk::Key::Escape && dropdowns_for_key.close_visible() {
                    gtk::glib::Propagation::Stop
                } else {
                    gtk::glib::Propagation::Proceed
                }
            });
            root.add_controller(key_controller);

            // Bubble phase: a bar button's own click gesture claims the
            // sequence first, so this only fires for clicks that reach the
            // bar window without being absorbed -- i.e., clicks on empty bar
            // space. Popover content lives on a separate xdg_popup surface,
            // so clicks inside the popover don't reach here either.
            let dropdowns_for_click = dropdowns.clone();
            let click = gtk::GestureClick::new();
            click.set_button(0);
            click.connect_pressed(move |_, _, _, _| {
                dropdowns_for_click.close_visible();
            });
            root.add_controller(click);
        }

        let end_marker = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        end_marker.set_size_request(1, 1);
        end_marker.add_css_class("bar-dropdown-end-marker");

        init.anchor_registry.register_bar(
            &connector,
            dropdowns.clone(),
            end_marker.upcast_ref::<gtk::Widget>(),
        );
        {
            let anchor_registry = init.anchor_registry.clone();
            let connector_for_invalidate = connector.clone();
            init.monitor.connect_invalidate(move |_| {
                anchor_registry.unregister_bar(&connector_for_invalidate);
            });
        }

        let mut model = Self {
            settings,
            services: init.services,
            dropdowns,
            anchor_registry: init.anchor_registry,
            connector,
            layout: BarLayout {
                monitor: String::new(),
                extends: None,
                show: true,
                left: Vec::new(),
                center: Vec::new(),
                right: Vec::new(),
            },
            css_provider,
            last_css: String::new(),
            left,
            center,
            right,
        };

        model.spawn_style_watcher(&sender);
        model.last_css = model.build_css();
        model.css_provider.load_from_string(&model.last_css);

        let widgets = view_output!();

        let is_vert = model.settings.is_vertical.get();
        Self::apply_orientations(
            &widgets.center_box,
            &widgets.left_box,
            &widgets.middle_box,
            &widgets.right_box,
            model.left.widget(),
            model.center.widget(),
            model.right.widget(),
            is_vert,
        );

        widgets.left_box.append(model.left.widget());
        widgets.middle_box.append(model.center.widget());
        widgets.right_box.append(model.right.widget());

        widgets.right_box.append(&end_marker);

        if visible_on_startup {
            root.present();
        }

        ComponentParts { model, widgets }
    }

    fn update_cmd(&mut self, msg: BarCmd, _sender: ComponentSender<Self>, root: &Self::Root) {
        match msg {
            BarCmd::LayoutLoaded(layout) => {
                self.apply_layout(layout, root);
            }
            BarCmd::StyleChanged => {
                let new_css = self.build_css();
                if new_css != self.last_css {
                    self.css_provider.load_from_string(&new_css);
                    self.last_css = new_css;
                }
            }
            BarCmd::DropdownAutohideChanged(autohide) => {
                self.dropdowns.set_all_autohide(autohide);
            }
            BarCmd::ExclusiveChanged(exclusive) => {
                Self::apply_exclusive_zone(root, exclusive);
            }
            BarCmd::LayerChanged => {
                let configured = self.services.config.config().bar.layer.get();
                apply_layer(root, configured, &self.services.config);
            }
        }
    }
}
