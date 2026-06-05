mod factory;
mod helpers;
mod messages;
mod methods;
mod watchers;

use gtk::prelude::*;
use relm4::{gtk, prelude::*};
use wayle_widgets::prelude::*;

pub(super) use self::factory::Factory;
use self::messages::{IdleDropdownCmd, IdleDropdownInit, IdleDropdownInput};
use crate::{
    i18n::t,
    services::idle_inhibit::IdleInhibitState,
    shell::bar::dropdowns::scaled_dimension,
};

const BASE_WIDTH: f32 = 320.0;

pub(crate) struct IdleDropdown {
    state: IdleInhibitState,
    scaled_width: i32,
    active: bool,
    duration_mins: u32,
    remaining_secs: Option<u32>,
    duration_entry: gtk::Entry,
}

#[relm4::component(pub(crate))]
impl Component for IdleDropdown {
    type Init = IdleDropdownInit;
    type Input = IdleDropdownInput;
    type Output = ();
    type CommandOutput = IdleDropdownCmd;

    view! {
        #[root]
        gtk::Popover {
            set_css_classes: &["dropdown", "idle-dropdown"],
            set_has_arrow: false,
            #[watch]
            set_width_request: model.scaled_width,

            #[template]
            Dropdown {

                #[template]
                DropdownHeader {
                    #[template_child]
                    icon {
                        set_visible: true,
                        #[watch]
                        set_icon_name: Some(
                            if model.active {
                                "tb-coffee-symbolic"
                            } else {
                                "tb-coffee-off-symbolic"
                            }
                        ),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("dropdown-idle-title"),
                    },
                    #[template_child]
                    actions {
                        #[template]
                        Switch {
                            #[watch]
                            #[block_signal(active_toggle)]
                            set_active: model.active,
                            connect_state_set[sender] => move |switch, active| {
                                sender.input(IdleDropdownInput::ToggleActive(active));
                                switch.set_state(active);
                                gtk::glib::Propagation::Stop
                            } @active_toggle,
                        },
                    },
                },

                #[template]
                DropdownContent {
                    add_css_class: "idle-content",

                    gtk::Box {
                        add_css_class: "idle-status",
                        set_orientation: gtk::Orientation::Vertical,

                        gtk::Box {
                            add_css_class: "idle-status-row",

                            gtk::Label {
                                add_css_class: "idle-status-key",
                                set_halign: gtk::Align::Start,
                                set_hexpand: true,
                                set_label: &t!("dropdown-idle-status-label"),
                            },

                            gtk::Label {
                                add_css_class: "idle-status-value",
                                set_halign: gtk::Align::End,
                                #[watch]
                                set_label: &model.state_label(),
                            },
                        },

                        gtk::Box {
                            add_css_class: "idle-status-row",

                            gtk::Label {
                                add_css_class: "idle-status-key",
                                set_halign: gtk::Align::Start,
                                set_hexpand: true,
                                set_label: &t!("dropdown-idle-duration-label"),
                            },

                            gtk::Label {
                                add_css_class: "idle-status-value",
                                set_halign: gtk::Align::End,
                                #[watch]
                                set_label: &model.duration_label(),
                            },
                        },

                        // Always render the remaining row so the popover never
                        // changes size. On Wayland an xdg_popup's dimensions
                        // are baked in at creation; growing it by toggling
                        // child visibility causes sway to dismiss the popup.
                        // The label itself shows "--" when inactive and "∞"
                        // when indefinite, so the row stays meaningful.
                        gtk::Box {
                            add_css_class: "idle-status-row",

                            gtk::Label {
                                add_css_class: "idle-status-key",
                                set_halign: gtk::Align::Start,
                                set_hexpand: true,
                                set_label: &t!("dropdown-idle-remaining-label"),
                            },

                            gtk::Label {
                                set_css_classes: &["idle-status-value", "idle-remaining"],
                                set_halign: gtk::Align::End,
                                #[watch]
                                set_label: &model.remaining_label(),
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "idle-presets",

                        #[template]
                        GhostButton {
                            add_css_class: "idle-preset",
                            connect_clicked => IdleDropdownInput::ExtendBy(15),
                            #[template_child]
                            label {
                                set_label: "+15m",
                            },
                        },

                        #[template]
                        GhostButton {
                            add_css_class: "idle-preset",
                            connect_clicked => IdleDropdownInput::ExtendBy(30),
                            #[template_child]
                            label {
                                set_label: "+30m",
                            },
                        },

                        #[template]
                        GhostButton {
                            add_css_class: "idle-preset",
                            connect_clicked => IdleDropdownInput::ExtendBy(60),
                            #[template_child]
                            label {
                                set_label: "+1h",
                            },
                        },

                        #[template]
                        GhostButton {
                            add_css_class: "idle-preset",
                            connect_clicked => IdleDropdownInput::EnableIndefinite,
                            #[template_child]
                            label {
                                set_label: "\u{221e}",
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "idle-duration-row",

                        model.duration_entry.clone() -> gtk::Entry {
                            add_css_class: "idle-duration-input",
                            set_hexpand: true,
                            set_placeholder_text: Some(&t!("dropdown-idle-duration-placeholder")),
                            connect_activate[sender] => move |entry| {
                                sender.input(IdleDropdownInput::SetDuration(
                                    entry.text().to_string(),
                                ));
                            },
                        },

                        #[template]
                        PrimaryButton {
                            add_css_class: "idle-duration-apply",
                            connect_clicked[sender, duration_entry = model.duration_entry.clone()] => move |_| {
                                sender.input(IdleDropdownInput::SetDuration(
                                    duration_entry.text().to_string(),
                                ));
                            },
                            #[template_child]
                            label {
                                set_label: &t!("dropdown-idle-set-duration"),
                            },
                        },
                    },
                },
            },
        }
    }

    fn init(
        init: Self::Init,
        _root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let state = init.idle_inhibit.state();
        let scale = init.config.config().styling.scale.get().value();

        watchers::spawn(&sender, &state, &init.config);

        let model = Self {
            active: state.active.get(),
            duration_mins: state.duration_mins.get(),
            remaining_secs: state.remaining_secs.get(),
            state,
            scaled_width: scaled_dimension(BASE_WIDTH, scale),
            duration_entry: gtk::Entry::new(),
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match msg {
            IdleDropdownInput::ToggleActive(active) => {
                if active {
                    self.state.enable(false);
                } else {
                    self.state.disable();
                }
            }
            IdleDropdownInput::SetDuration(text) => {
                let Some(minutes) = helpers::parse_duration_minutes(&text) else {
                    self.duration_entry.add_css_class(TextInputClass::ERROR);
                    return;
                };
                self.duration_entry.remove_css_class(TextInputClass::ERROR);
                self.duration_entry.set_text("");
                self.apply_duration(minutes);
            }
            IdleDropdownInput::ExtendBy(minutes) => {
                self.duration_entry.remove_css_class(TextInputClass::ERROR);
                self.state.extend(minutes);
            }
            IdleDropdownInput::EnableIndefinite => {
                self.duration_entry.remove_css_class(TextInputClass::ERROR);
                self.apply_duration(0);
            }
        }
    }

    fn update_cmd(
        &mut self,
        msg: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match msg {
            IdleDropdownCmd::ActiveChanged(active) => self.active = active,
            IdleDropdownCmd::DurationChanged(minutes) => self.duration_mins = minutes,
            IdleDropdownCmd::RemainingChanged(remaining) => self.remaining_secs = remaining,
            IdleDropdownCmd::ScaleChanged(scale) => {
                self.scaled_width = scaled_dimension(BASE_WIDTH, scale);
            }
        }
    }
}
