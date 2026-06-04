use std::sync::Arc;

use futures::StreamExt;
use relm4::ComponentSender;
use tracing::warn;
use wayle_config::schemas::modules::KeybindModeConfig;
use wayle_sway::{Event, SwayService};
use wayle_widgets::watch;

use super::SwayKeybindMode;
use crate::shell::bar::modules::keybind_mode::messages::KeybindModeCmd;

/// Sway's default binding mode is named "default". Normalize it to the empty
/// string so the shared helpers display it via the i18n fallback and apply
/// `auto-hide` consistently with Hyprland (which signals "no submap" with "").
const SWAY_DEFAULT_MODE: &str = "default";

pub(super) fn spawn_watchers(
    sender: &ComponentSender<SwayKeybindMode>,
    config: &KeybindModeConfig,
    sway: &Option<Arc<SwayService>>,
) {
    spawn_mode_watcher(sender, config, sway);
    spawn_config_watchers(sender, config);
}

fn spawn_mode_watcher(
    sender: &ComponentSender<SwayKeybindMode>,
    config: &KeybindModeConfig,
    sway: &Option<Arc<SwayService>>,
) {
    let Some(sway) = sway.clone() else {
        warn!(
            service = "SwayService",
            module = "keybind-mode",
            "unavailable, skipping watcher"
        );
        return;
    };

    let format = config.format.clone();
    sender.command(move |out, shutdown| {
        watch_mode_events(sway.clone(), format.clone(), out, shutdown)
    });
}

async fn watch_mode_events(
    sway: Arc<SwayService>,
    format: wayle_config::ConfigProperty<String>,
    out: relm4::Sender<KeybindModeCmd>,
    shutdown: relm4::ShutdownReceiver,
) {
    let mut events = sway.events();
    let shutdown_fut = shutdown.wait();
    tokio::pin!(shutdown_fut);

    loop {
        tokio::select! {
            () = &mut shutdown_fut => return,
            event = events.next() => {
                let Some(Event::Mode(mode_event)) = event else {
                    continue;
                };
                let name = if mode_event.change == SWAY_DEFAULT_MODE {
                    String::new()
                } else {
                    mode_event.change
                };
                let _ = out.send(KeybindModeCmd::ModeChanged {
                    name,
                    format: format.get(),
                });
            }
        }
    }
}

fn spawn_config_watchers(sender: &ComponentSender<SwayKeybindMode>, config: &KeybindModeConfig) {
    let format = config.format.clone();
    watch!(sender, [format.watch()], |out| {
        let _ = out.send(KeybindModeCmd::FormatChanged);
    });

    let auto_hide = config.auto_hide.clone();
    watch!(sender, [auto_hide.watch()], |out| {
        let _ = out.send(KeybindModeCmd::AutoHideChanged);
    });

    let icon_name = config.icon_name.clone();
    watch!(sender, [icon_name.watch()], |out| {
        let _ = out.send(KeybindModeCmd::UpdateIcon(icon_name.get().clone()));
    });
}
