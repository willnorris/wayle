//! Sway workspace buttons for the bar.
//!
//! High level flow tldr:
//!   Workspace event (Init/Empty/Move/Focus/Rename/Reload) -> WorkspacesChanged
//!     -> full rebuild_buttons
//!   Workspace::Urgent -> UrgentChanged -> start/stop blink timer as needed,
//!     then update_active_state
//!   Window/Output event -> WorkspacesChanged (window count can change the
//!     occupied/empty distinction)
//!   focused_workspace_id change -> ActiveWorkspaceChanged -> set
//!     active_workspace_id and update_active_state
//!   BlinkTick -> toggle blink_on, update_active_state for the pulse
//!
//! Urgency in Sway is reported on the workspace itself (not per-window like
//! Hyprland), so the bookkeeping is just "is any visible workspace urgent?"
//! and a global blink timer.

mod button;
mod factory;
mod filtering;
mod helpers;
mod messages;
mod methods;
mod styling;
mod watchers;

use std::{sync::Arc, time::Duration};

use gtk::prelude::*;
use relm4::{factory::FactoryVecDeque, prelude::*};
use tokio_util::sync::CancellationToken;
use wayle_config::ConfigService;
use wayle_sway::SwayService;
use wayle_widgets::{prelude::BarSettings, utils::force_window_resize};

use self::button::{WorkspaceButton, WorkspaceButtonOutput};
pub(crate) use self::{
    factory::Factory,
    messages::{SwayWorkspacesCmd, SwayWorkspacesInit, SwayWorkspacesMsg},
};
use crate::shell::helpers::COMPONENT_CSS_PRIORITY;

const BLINK_INTERVAL: Duration = Duration::from_millis(500);

pub(crate) struct SwayWorkspaces {
    sway: Option<Arc<SwayService>>,
    config: Arc<ConfigService>,
    settings: BarSettings,
    active_workspace_id: Option<i64>,
    blink_on: bool,
    blink_token: Option<CancellationToken>,
    css_provider: gtk::CssProvider,
    buttons: FactoryVecDeque<WorkspaceButton>,
}

#[relm4::component(pub(crate))]
impl Component for SwayWorkspaces {
    type Init = SwayWorkspacesInit;
    type Input = SwayWorkspacesMsg;
    type Output = ();
    type CommandOutput = SwayWorkspacesCmd;

    view! {
        gtk::Box {
            add_css_class: "workspaces",
            #[watch]
            set_orientation: model.orientation(),
            #[watch]
            set_hexpand: model.is_vertical(),
            #[watch]
            set_vexpand: !model.is_vertical(),
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let config = init.config.config();
        let workspaces_config = &config.modules.sway_workspaces;
        let theme_provider = config.styling.theme_provider.clone();

        let active_id = Self::initial_active_workspace(&init.sway);
        let bar_scale = config.bar.scale.clone();

        watchers::spawn_watchers(
            &sender,
            workspaces_config,
            &init.sway,
            theme_provider,
            bar_scale,
            &init.settings,
        );

        let css_provider = gtk::CssProvider::new();
        gtk::style_context_add_provider_for_display(
            &root.display(),
            &css_provider,
            COMPONENT_CSS_PRIORITY,
        );

        let buttons = FactoryVecDeque::builder().launch(root.clone()).forward(
            sender.input_sender(),
            |output| match output {
                WorkspaceButtonOutput::Clicked(id) => SwayWorkspacesMsg::WorkspaceClicked(id),
                WorkspaceButtonOutput::ScrollUp => SwayWorkspacesMsg::ScrollUp,
                WorkspaceButtonOutput::ScrollDown => SwayWorkspacesMsg::ScrollDown,
            },
        );

        let mut model = Self {
            sway: init.sway,
            config: init.config,
            settings: init.settings,
            active_workspace_id: active_id,
            blink_on: false,
            blink_token: None,
            css_provider,
            buttons,
        };

        styling::apply_styling(&model.css_provider, &model.config, &model.settings);
        model.rebuild_buttons();

        // Sway can already have urgent workspaces at startup (e.g. wayle starting
        // mid-session). Kick off the blink timer once if so.
        let any_urgent = model
            .sway
            .as_ref()
            .map(|sway| sway.workspaces.get().iter().any(|w| w.urgent.get()))
            .unwrap_or(false);
        if any_urgent {
            model.start_blink_timer(&sender);
        }

        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match msg {
            SwayWorkspacesMsg::WorkspaceClicked(id) => {
                self.switch_to_workspace_id(id);
            }
            SwayWorkspacesMsg::ScrollUp => {
                self.navigate_workspace(-1);
            }
            SwayWorkspacesMsg::ScrollDown => {
                self.navigate_workspace(1);
            }
        }
    }

    fn update_cmd(&mut self, msg: SwayWorkspacesCmd, sender: ComponentSender<Self>, root: &Self::Root) {
        match msg {
            SwayWorkspacesCmd::WorkspacesChanged => {
                self.rebuild_buttons();
                self.refresh_blink_for_urgency(&sender);
                force_window_resize(root);
            }
            SwayWorkspacesCmd::ConfigChanged => {
                styling::apply_styling(&self.css_provider, &self.config, &self.settings);
                self.rebuild_buttons();
                force_window_resize(root);
            }
            SwayWorkspacesCmd::ActiveWorkspaceChanged(id) => {
                self.active_workspace_id = id;
                let has_min_workspace_count = self
                    .config
                    .config()
                    .modules
                    .sway_workspaces
                    .min_workspace_count
                    .get()
                    > 0;
                if has_min_workspace_count {
                    self.rebuild_buttons();
                } else {
                    self.update_active_state();
                }
            }
            SwayWorkspacesCmd::UrgentChanged => {
                self.refresh_blink_for_urgency(&sender);
                self.update_active_state();
            }
            SwayWorkspacesCmd::BlinkTick => {
                self.blink_on = !self.blink_on;
                self.update_active_state();
            }
        }
    }
}

impl Drop for SwayWorkspaces {
    fn drop(&mut self) {
        gtk::style_context_remove_provider_for_display(
            &self.buttons.widget().display(),
            &self.css_provider,
        );
    }
}
