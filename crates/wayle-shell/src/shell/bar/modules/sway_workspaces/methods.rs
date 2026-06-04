use std::sync::Arc;

use gtk::prelude::*;
use relm4::prelude::*;
use tracing::{debug, warn};
use wayle_config::schemas::{bar::BorderLocation, modules::SwayWorkspacesConfig};
use wayle_sway::SwayService;

use super::{
    BLINK_INTERVAL, SwayWorkspaces,
    button::{ButtonBuildContext, WorkspaceButtonInput, build_button_init},
    filtering::{
        FilterContext, FilteredWorkspace, WorkspaceData, calculate_navigation_index,
        filter_workspaces,
    },
    messages::SwayWorkspacesCmd,
};

impl SwayWorkspaces {
    pub(super) fn is_vertical(&self) -> bool {
        self.settings.is_vertical.get()
    }

    pub(super) fn orientation(&self) -> gtk::Orientation {
        if self.is_vertical() {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        }
    }

    pub(super) fn initial_active_workspace(sway: &Option<Arc<SwayService>>) -> Option<i64> {
        sway.as_ref().and_then(|sway| sway.focused_workspace_id.get())
    }

    pub(super) fn rebuild_buttons(&mut self) {
        debug!(
            bar_monitor = ?self.settings.monitor_name,
            active_workspace = ?self.active_workspace_id,
            "rebuild_buttons called"
        );

        let Some(sway) = &self.sway else {
            warn!(module = "sway-workspaces", "SwayService unavailable");
            return;
        };

        let config = self.config.config();
        let ws_config = &config.modules.sway_workspaces;
        let is_vertical = self.is_vertical();

        self.update_border_classes(ws_config.border_show.get());

        let workspaces = self.filtered_workspaces(sway, ws_config);

        let urgent_show = ws_config.urgent_show.get();
        let button_inits: Vec<_> = workspaces
            .iter()
            .map(|workspace| {
                let pulse_on = self.blink_on && urgent_show && workspace.urgent;
                let ctx = ButtonBuildContext {
                    id: workspace.id,
                    name: &workspace.name,
                    windows: workspace.windows,
                    is_active: Some(workspace.id) == self.active_workspace_id,
                    is_urgent: pulse_on,
                    is_vertical,
                };
                build_button_init(&ctx, ws_config)
            })
            .collect();

        let mut guard = self.buttons.guard();
        guard.clear();
        for init in button_inits {
            guard.push_back(init);
        }
    }

    pub(super) fn filtered_workspaces(
        &self,
        sway: &Arc<SwayService>,
        config: &SwayWorkspacesConfig,
    ) -> Vec<FilteredWorkspace> {
        let all_workspaces = sway.workspaces.get();
        let ignore_patterns = config.workspace_ignore.get();

        let workspace_data: Vec<WorkspaceData> = all_workspaces
            .iter()
            .map(|workspace| WorkspaceData {
                id: workspace.id.get(),
                num: workspace.num.get(),
                name: workspace.name.get(),
                output: workspace.output.get(),
                windows: 0,
                urgent: workspace.urgent.get(),
            })
            .collect();

        let ctx = FilterContext {
            monitor_specific: config.monitor_specific.get(),
            min_workspace_count: config.min_workspace_count.get(),
            bar_monitor: self.settings.monitor_name.as_deref(),
            ignore_patterns: &ignore_patterns,
        };

        let mut filtered = filter_workspaces(&workspace_data, &ctx);

        let occupied: std::collections::HashMap<i64, u16> = all_workspaces
            .iter()
            .map(|workspace| (workspace.id.get(), occupied_window_count(workspace)))
            .collect();
        for filtered_workspace in &mut filtered {
            if let Some(count) = occupied.get(&filtered_workspace.id) {
                filtered_workspace.windows = *count;
            }
        }

        filtered
    }

    pub(super) fn update_active_state(&mut self) {
        let Some(sway) = &self.sway else {
            return;
        };

        let config = self.config.config();
        let ws_config = &config.modules.sway_workspaces;
        let urgent_show = ws_config.urgent_show.get();

        let workspace_lookup: std::collections::HashMap<i64, (u16, bool)> = sway
            .workspaces
            .get()
            .iter()
            .map(|workspace| {
                (
                    workspace.id.get(),
                    (occupied_window_count(workspace), workspace.urgent.get()),
                )
            })
            .collect();

        for idx in 0..self.buttons.len() {
            let Some(button) = self.buttons.get(idx) else {
                continue;
            };
            let button_id = button.id();
            let (windows, urgent) = workspace_lookup
                .get(&button_id)
                .copied()
                .unwrap_or((0, false));
            let is_urgent = self.blink_on && urgent_show && urgent;

            self.buttons.send(
                idx,
                WorkspaceButtonInput::UpdateState {
                    windows,
                    is_active: Some(button_id) == self.active_workspace_id,
                    is_urgent,
                },
            );
        }
    }

    pub(super) fn switch_to_workspace_by_name(&self, name: &str) {
        let Some(sway) = &self.sway else {
            return;
        };
        let sway = sway.clone();
        let name = name.to_string();
        tokio::spawn(async move {
            if let Err(err) = sway.focus_workspace_by_name(&name).await {
                warn!(error = %err, workspace = %name, "cannot focus workspace");
            }
        });
    }

    pub(super) fn switch_to_placeholder_workspace(&self, num: i32) {
        let Some(sway) = &self.sway else {
            return;
        };
        let sway = sway.clone();
        tokio::spawn(async move {
            if let Err(err) = sway.focus_workspace_by_num(num).await {
                warn!(error = %err, workspace_num = num, "cannot focus placeholder workspace");
            }
        });
    }

    pub(super) fn switch_to_workspace_id(&self, id: i64) {
        let Some(sway) = &self.sway else {
            return;
        };
        if id < 0 {
            // placeholder synthesised from min-workspace-count; use the numeric form
            self.switch_to_placeholder_workspace((-id) as i32);
            return;
        }
        let Some(workspace) = sway.workspace(id) else {
            warn!(workspace = id, "workspace id not in snapshot, skipping focus");
            return;
        };
        let name = workspace.name.get();
        self.switch_to_workspace_by_name(&name);
    }

    pub(super) fn navigate_workspace(&self, direction: i64) {
        let Some(sway) = &self.sway else {
            return;
        };

        let config = self.config.config();
        let ws_config = &config.modules.sway_workspaces;
        let workspaces = self.filtered_workspaces(sway, ws_config);

        if workspaces.is_empty() {
            return;
        }

        let current_idx = self
            .active_workspace_id
            .and_then(|active| workspaces.iter().position(|workspace| workspace.id == active))
            .unwrap_or(0);

        let new_idx = calculate_navigation_index(current_idx, direction, workspaces.len());

        if let Some(workspace) = workspaces.get(new_idx) {
            if workspace.is_placeholder {
                self.switch_to_placeholder_workspace(workspace.num);
            } else {
                self.switch_to_workspace_by_name(&workspace.name);
            }
        }
    }

    pub(super) fn start_blink_timer(&mut self, sender: &ComponentSender<Self>) {
        self.stop_blink_timer();
        self.blink_on = true;

        let token = tokio_util::sync::CancellationToken::new();
        let cancel = token.clone();
        self.blink_token = Some(token);

        sender.command(move |out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);

            let mut interval = tokio::time::interval(BLINK_INTERVAL);
            interval.tick().await;

            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    () = cancel.cancelled() => break,
                    _ = interval.tick() => {
                        let _ = out.send(SwayWorkspacesCmd::BlinkTick);
                    }
                }
            }
        });
    }

    pub(super) fn stop_blink_timer(&mut self) {
        if let Some(token) = self.blink_token.take() {
            token.cancel();
        }
        self.blink_on = false;
    }

    pub(super) fn refresh_blink_for_urgency(&mut self, sender: &ComponentSender<Self>) {
        let Some(sway) = &self.sway else {
            return;
        };
        let any_urgent = sway.workspaces.get().iter().any(|w| w.urgent.get());

        if any_urgent && self.blink_token.is_none() {
            self.start_blink_timer(sender);
        } else if !any_urgent {
            self.stop_blink_timer();
        }
    }

    pub(super) fn update_border_classes(&self, show_border: bool) {
        let container = self.buttons.widget();
        for location in [
            BorderLocation::Top,
            BorderLocation::Bottom,
            BorderLocation::Left,
            BorderLocation::Right,
            BorderLocation::All,
        ] {
            if let Some(class) = location.css_class() {
                container.remove_css_class(class);
            }
        }

        if show_border && let Some(class) = self.settings.border_location.get().css_class() {
            container.add_css_class(class);
        }
    }
}

/// Sway workspace IPC doesn't expose a window count directly; we infer it from
/// the layout `representation`, treating an empty representation as no windows
/// and any non-empty string as occupied.
///
/// This is a coarse signal — sufficient for the active/occupied/empty
/// distinction the UI uses — but cannot give an accurate per-workspace tally
/// without walking `get_tree()`. Treat values >0 as "has windows" only.
fn occupied_window_count(workspace: &Arc<wayle_sway::core::Workspace>) -> u16 {
    match workspace.representation.get() {
        Some(repr) if !repr.is_empty() => 1,
        _ => 0,
    }
}
