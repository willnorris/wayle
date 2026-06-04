use std::rc::Rc;

use relm4::prelude::*;
use tracing::warn;
use wayle_widgets::prelude::BarSettings;

use super::{HyprlandKeybindMode, KeybindModeInit, SwayKeybindMode};
use crate::shell::{
    bar::{
        dropdowns::DropdownRegistry,
        modules::{
            compositor::Compositor,
            registry::{ModuleFactory, ModuleInstance, dynamic_controller, require_service},
        },
    },
    services::ShellServices,
};

pub(crate) struct Factory;

impl ModuleFactory for Factory {
    fn create(
        settings: &BarSettings,
        services: &ShellServices,
        dropdowns: &Rc<DropdownRegistry>,
        class: Option<String>,
    ) -> Option<ModuleInstance> {
        let init = KeybindModeInit {
            settings: settings.clone(),
            hyprland: services.hyprland.clone(),
            sway: services.sway.clone(),
            config: services.config.clone(),
            dropdowns: dropdowns.clone(),
        };

        let controller = match Compositor::detect() {
            Compositor::Hyprland => {
                require_service("keybind-mode", "hyprland", services.hyprland.clone())?;
                dynamic_controller(HyprlandKeybindMode::builder().launch(init).detach())
            }
            Compositor::Sway => {
                require_service("keybind-mode", "sway", services.sway.clone())?;
                dynamic_controller(SwayKeybindMode::builder().launch(init).detach())
            }
            other => {
                warn!(
                    module = "keybind-mode",
                    compositor = ?other,
                    "module requires hyprland or sway, skipping"
                );
                return None;
            }
        };

        Some(ModuleInstance { controller, class })
    }
}
