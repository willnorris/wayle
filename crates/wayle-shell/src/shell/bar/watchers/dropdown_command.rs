//! Drives CLI dropdown commands through the anchor registry.
//!
//! Watches [`ShellIpcState::dropdown_command`] from the GTK main loop and
//! dispatches each command against [`DropdownAnchorRegistry`]. Picks the
//! anchor based on `--monitor` (if any), the focused monitor (compositor
//! permitting), then the first matching configured anchor, then a bar's
//! right-edge fallback.

use futures::StreamExt;
use relm4::spawn_local;
use tracing::{debug, warn};

use crate::{
    services::shell_ipc::DropdownCommand,
    shell::{
        bar::dropdowns::{self, DropdownAnchorRegistry, DropdownTarget, TargetKind},
        services::ShellServices,
    },
};

/// Spawns the dropdown-command watcher on the GTK main loop.
///
/// Skips the initial `None` value and processes every later command.
pub(crate) fn spawn(services: &ShellServices, anchors: &std::rc::Rc<DropdownAnchorRegistry>) {
    let state = services.shell_ipc.state();
    let services = services.clone();
    let anchors = anchors.clone();
    let mut stream = state.dropdown_command.watch();

    spawn_local(async move {
        // Skip the initial `None` snapshot — only act on real commands.
        while let Some(value) = stream.next().await {
            let Some(command) = value else { continue };
            handle(&services, &anchors, command);
        }
    });
}

fn handle(
    services: &ShellServices,
    anchors: &DropdownAnchorRegistry,
    command: DropdownCommand,
) {
    let state = services.shell_ipc.state();
    let connectors = state.connectors.get();
    let hidden = state.hidden_bars.get();
    let is_hidden = |connector: &str| hidden.contains(connector);

    let focused = focused_monitor(services);
    debug!(
        seq = command.seq,
        name = %command.name,
        monitor = %command.monitor,
        kind = ?command.kind,
        focused = ?focused,
        "handling dropdown command"
    );

    let Some(target) = anchors.pick_target(
        &command.monitor,
        focused.as_deref(),
        &command.name,
        &connectors,
        &is_hidden,
    ) else {
        warn!(
            name = %command.name,
            monitor = %command.monitor,
            "no anchor available for dropdown command"
        );
        return;
    };

    invoke(&target, &command.name, command.kind);
}

fn invoke(
    target: &DropdownTarget,
    name: &str,
    kind: crate::services::shell_ipc::DropdownCommandKind,
) {
    match target.kind {
        TargetKind::Configured | TargetKind::Fallback => {
            dropdowns::invoke_for_widget(&target.registry, name, &target.widget, kind);
        }
    }
}

/// Detects the focused monitor connector by reading whichever compositor
/// service is available. Returns `None` if none of the supported compositors
/// are connected or none report focus.
fn focused_monitor(services: &ShellServices) -> Option<String> {
    if let Some(hyprland) = &services.hyprland {
        for monitor in hyprland.monitors.get() {
            if monitor.focused.get() {
                return Some(monitor.name.get());
            }
        }
    }

    if let Some(mango) = &services.mango {
        for monitor in mango.monitors.get() {
            if monitor.is_active {
                return Some(monitor.name.clone());
            }
        }
    }

    if let Some(niri) = &services.niri {
        for workspace in niri.workspaces.get().values() {
            if workspace.is_focused.get()
                && let Some(output) = workspace.output.get()
            {
                return Some(output);
            }
        }
    }

    if let Some(sway) = &services.sway {
        let focused_id = sway.focused_workspace_id.get()?;
        for workspace in sway.workspaces.get() {
            if workspace.id.get() == focused_id {
                return Some(workspace.output.get());
            }
        }
    }

    None
}
