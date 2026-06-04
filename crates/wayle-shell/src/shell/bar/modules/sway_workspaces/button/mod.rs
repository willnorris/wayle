mod methods;

use gtk::prelude::*;
use relm4::{factory::FactoryComponent, prelude::*};
use wayle_config::schemas::modules::{ActiveIndicator, DisplayMode, SwayWorkspacesConfig};

use crate::shell::bar::modules::sway_workspaces::helpers::{
    WorkspaceState, compute_static_css_classes, determine_workspace_state,
    workspace_id_css_class, workspace_name_css_class,
};

const WORKSPACE_LABEL_CSS: &str = "workspace-label";
const WORKSPACE_CUSTOM_ICON_CSS: &str = "workspace-custom-icon";
const WORKSPACE_DIVIDER_CSS: &str = "workspace-divider";

/// Context for building a workspace button.
#[derive(Debug, Clone)]
pub(crate) struct ButtonBuildContext<'a> {
    pub id: i64,
    pub name: &'a str,
    pub windows: u16,
    pub is_active: bool,
    pub is_urgent: bool,
    pub is_vertical: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct WorkspaceButtonInit {
    pub id: i64,
    pub name: String,
    pub windows: u16,
    pub is_active: bool,
    pub is_urgent: bool,
    pub is_vertical: bool,

    pub display_mode: DisplayMode,
    pub active_indicator: ActiveIndicator,
    pub label_use_name: bool,
    pub mapped_icon: Option<String>,
    pub mapped_label: Option<String>,
    pub divider: String,

    pub show_app_icons: bool,
}

pub(crate) struct WorkspaceButton {
    id: i64,
    pub(super) state: WorkspaceState,
    pub(super) is_urgent: bool,
    pub(super) css_id_class: String,
    pub(super) css_name_class: String,
    pub(super) static_classes: Vec<&'static str>,

    pub(super) name: String,
    pub(super) display_mode: DisplayMode,
    pub(super) label_use_name: bool,
    pub(super) mapped_icon: Option<String>,
    pub(super) mapped_label: Option<String>,
    pub(super) divider: String,
    pub(super) is_vertical: bool,

    pub(super) show_app_icons: bool,
}

#[derive(Debug)]
pub(crate) enum WorkspaceButtonInput {
    UpdateState {
        windows: u16,
        is_active: bool,
        is_urgent: bool,
    },
}

#[derive(Debug)]
pub(crate) enum WorkspaceButtonOutput {
    Clicked(i64),
    ScrollUp,
    ScrollDown,
}

#[relm4::factory(pub(crate))]
impl FactoryComponent for WorkspaceButton {
    type Init = WorkspaceButtonInit;
    type Input = WorkspaceButtonInput;
    type Output = WorkspaceButtonOutput;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Button {
            #[watch]
            set_css_classes: &self.current_css_classes(),

            connect_clicked[sender, id = self.id] => move |_| {
                sender.output(WorkspaceButtonOutput::Clicked(id)).ok();
            },

            #[name = "content"]
            gtk::Box {
                add_css_class: "workspace-content",
                #[watch]
                set_orientation: self.orientation(),
                #[watch]
                set_halign: self.content_halign(),
                #[watch]
                set_valign: self.content_valign(),

                #[name = "identity_row"]
                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_halign: gtk::Align::Center,

                    #[name = "identity"]
                    gtk::Box {},

                    #[name = "divider"]
                    gtk::Label {
                        add_css_class: WORKSPACE_DIVIDER_CSS,
                        #[watch]
                        set_visible: self.show_divider(),
                        #[watch]
                        set_label: &self.divider,
                        set_valign: gtk::Align::Center,
                    },
                },
            },
        }
    }

    fn init_model(init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        let state = determine_workspace_state(init.is_active, init.windows);
        let static_classes =
            compute_static_css_classes(init.active_indicator.css_class(), init.is_vertical);

        Self {
            id: init.id,
            state,
            is_urgent: init.is_urgent,
            css_id_class: workspace_id_css_class(init.id),
            css_name_class: workspace_name_css_class(&init.name),
            static_classes,

            name: init.name,
            display_mode: init.display_mode,
            label_use_name: init.label_use_name,
            mapped_icon: init.mapped_icon,
            mapped_label: init.mapped_label,
            divider: init.divider,
            is_vertical: init.is_vertical,

            show_app_icons: init.show_app_icons,
        }
    }

    fn init_widgets(
        &mut self,
        _index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &<Self::ParentWidget as relm4::factory::FactoryView>::ReturnedWidget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();

        let scroll_controller = gtk::EventControllerScroll::new(
            gtk::EventControllerScrollFlags::VERTICAL | gtk::EventControllerScrollFlags::DISCRETE,
        );
        scroll_controller.connect_scroll({
            let sender = sender.clone();
            move |_, _dx, dy| {
                if dy > 0.0 {
                    sender.output(WorkspaceButtonOutput::ScrollDown).ok();
                } else if dy < 0.0 {
                    sender.output(WorkspaceButtonOutput::ScrollUp).ok();
                }
                gtk::glib::Propagation::Stop
            }
        });
        root.add_controller(scroll_controller);

        self.populate_identity(&widgets.identity);

        widgets
    }

    fn update(&mut self, msg: Self::Input, _sender: FactorySender<Self>) {
        match msg {
            WorkspaceButtonInput::UpdateState {
                windows,
                is_active,
                is_urgent,
            } => {
                self.state = determine_workspace_state(is_active, windows);
                self.is_urgent = is_urgent;
            }
        }
    }
}

pub(crate) fn build_button_init(
    ctx: &ButtonBuildContext<'_>,
    config: &SwayWorkspacesConfig,
) -> WorkspaceButtonInit {
    let workspace_map = config.workspace_map.get();
    let mapped_style = workspace_map.get(ctx.name);
    let mapped_icon = mapped_style.and_then(|style| style.icon.clone());
    let mapped_label = mapped_style.and_then(|style| style.label.clone());

    WorkspaceButtonInit {
        id: ctx.id,
        name: ctx.name.to_string(),
        windows: ctx.windows,
        is_active: ctx.is_active,
        is_urgent: ctx.is_urgent,
        is_vertical: ctx.is_vertical,

        display_mode: config.display_mode.get(),
        active_indicator: config.active_indicator.get(),
        label_use_name: config.label_use_name.get(),
        mapped_icon,
        mapped_label,
        divider: config.divider.get(),

        show_app_icons: config.app_icons_show.get(),
    }
}
