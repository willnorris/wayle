use std::sync::Arc;

use futures::StreamExt;
use relm4::ComponentSender;
use tracing::warn;
use wayle_config::{
    ConfigProperty,
    schemas::{
        modules::SwayWorkspacesConfig,
        styling::{ScaleFactor, ThemeProvider},
    },
};
use wayle_sway::{Event, SwayService, WorkspaceChange};
use wayle_widgets::{prelude::BarSettings, watch};

use super::SwayWorkspaces;
use crate::shell::bar::modules::sway_workspaces::messages::SwayWorkspacesCmd;

pub(super) fn spawn_watchers(
    sender: &ComponentSender<SwayWorkspaces>,
    config: &SwayWorkspacesConfig,
    sway: &Option<Arc<SwayService>>,
    theme_provider: ConfigProperty<ThemeProvider>,
    bar_scale: ConfigProperty<ScaleFactor>,
    settings: &BarSettings,
) {
    spawn_sway_watchers(sender, sway);
    spawn_config_watchers(sender, config, theme_provider, bar_scale, settings);
}

fn spawn_sway_watchers(sender: &ComponentSender<SwayWorkspaces>, sway: &Option<Arc<SwayService>>) {
    let Some(sway) = sway.clone() else {
        warn!(
            service = "SwayService",
            module = "sway-workspaces",
            "unavailable, skipping watcher"
        );
        return;
    };

    let workspaces = sway.workspaces.clone();
    watch!(sender, [workspaces.watch()], |out| {
        let _ = out.send(SwayWorkspacesCmd::WorkspacesChanged);
    });

    let focused = sway.focused_workspace_id.clone();
    watch!(sender, [focused.watch()], |out| {
        let _ = out.send(SwayWorkspacesCmd::ActiveWorkspaceChanged(focused.get()));
    });

    sender.command({
        let sway_clone = sway.clone();
        move |out, shutdown| watch_workspace_events(sway_clone.clone(), out, shutdown)
    });
}

async fn watch_workspace_events(
    sway: Arc<SwayService>,
    out: relm4::Sender<SwayWorkspacesCmd>,
    shutdown: relm4::ShutdownReceiver,
) {
    let mut events = sway.events();
    let shutdown_fut = shutdown.wait();
    tokio::pin!(shutdown_fut);

    loop {
        tokio::select! {
            () = &mut shutdown_fut => return,
            event = events.next() => {
                let Some(event) = event else { continue; };
                match event {
                    Event::Workspace(workspace_event) => match workspace_event.change {
                        WorkspaceChange::Urgent => {
                            let _ = out.send(SwayWorkspacesCmd::UrgentChanged);
                        }
                        _ => {
                            let _ = out.send(SwayWorkspacesCmd::WorkspacesChanged);
                        }
                    },
                    Event::Window(_) | Event::Output(_) => {
                        let _ = out.send(SwayWorkspacesCmd::WorkspacesChanged);
                    }
                    _ => {}
                }
            }
        }
    }
}

fn spawn_config_watchers(
    sender: &ComponentSender<SwayWorkspaces>,
    config: &SwayWorkspacesConfig,
    theme_provider: ConfigProperty<ThemeProvider>,
    bar_scale: ConfigProperty<ScaleFactor>,
    settings: &BarSettings,
) {
    let min_count = config.min_workspace_count.clone();
    let monitor_specific = config.monitor_specific.clone();
    let urgent_show = config.urgent_show.clone();
    let urgent_mode = config.urgent_mode.clone();
    let display_mode = config.display_mode.clone();
    let label_use_name = config.label_use_name.clone();
    let divider = config.divider.clone();
    let app_icons_show = config.app_icons_show.clone();
    let app_icons_dedupe = config.app_icons_dedupe.clone();
    let app_icons_fallback = config.app_icons_fallback.clone();
    let app_icons_empty = config.app_icons_empty.clone();
    let icon_gap = config.icon_gap.clone();
    let icon_size = config.icon_size.clone();
    let label_size = config.label_size.clone();
    let workspace_padding = config.workspace_padding.clone();
    let workspace_ignore = config.workspace_ignore.clone();
    let active_indicator = config.active_indicator.clone();
    let active_color = config.active_color.clone();
    let occupied_color = config.occupied_color.clone();
    let empty_color = config.empty_color.clone();
    let container_bg_color = config.container_bg_color.clone();
    let border_show = config.border_show.clone();
    let border_color = config.border_color.clone();
    let workspace_map = config.workspace_map.clone();
    let app_icon_map = config.app_icon_map.clone();
    let border_width = settings.border_width.clone();
    let border_location = settings.border_location.clone();
    let is_vertical = settings.is_vertical.clone();

    watch!(
        sender,
        [
            min_count.watch(),
            monitor_specific.watch(),
            urgent_show.watch(),
            urgent_mode.watch(),
            display_mode.watch(),
            label_use_name.watch(),
            divider.watch(),
            app_icons_show.watch(),
            app_icons_dedupe.watch(),
            app_icons_fallback.watch(),
            app_icons_empty.watch(),
            icon_gap.watch(),
            icon_size.watch(),
            label_size.watch(),
            workspace_padding.watch(),
            workspace_ignore.watch(),
            active_indicator.watch(),
            active_color.watch(),
            occupied_color.watch(),
            empty_color.watch(),
            container_bg_color.watch(),
            border_show.watch(),
            border_color.watch(),
            workspace_map.watch(),
            app_icon_map.watch(),
            theme_provider.watch(),
            bar_scale.watch(),
            border_width.watch(),
            border_location.watch(),
            is_vertical.watch()
        ],
        |out| {
            let _ = out.send(SwayWorkspacesCmd::ConfigChanged);
        }
    );
}
