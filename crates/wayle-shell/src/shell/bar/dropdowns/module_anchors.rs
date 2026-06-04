//! Maps a [`BarModule`] variant to the dropdown click actions configured on it.
//!
//! Centralises the per-module config introspection so [`BarItemFactory`] can
//! register dropdown anchors without each individual module factory knowing
//! about [`DropdownAnchorRegistry`].
//!
//! [`BarItemFactory`]: crate::shell::bar::factory::BarItemFactory

use wayle_config::{
    ClickAction, Config,
    schemas::{bar::BarModule, modules::NiriWorkspacesConfig},
};

/// Returns the dropdown click actions configured on `module`.
///
/// Modules that have no concept of click actions (separators, system tray,
/// raw indicators) return an empty vector. Modules whose click-action type is
/// the workspace-specific [`WorkspaceClickAction`] enum are translated into
/// the equivalent [`ClickAction::Dropdown`] entries so anchor registration is
/// uniform.
///
/// [`WorkspaceClickAction`]:
///     wayle_config::schemas::modules::WorkspaceClickAction
#[allow(clippy::too_many_lines)]
pub(crate) fn click_actions_for(module: &BarModule, config: &Config) -> Vec<ClickAction> {
    let modules = &config.modules;
    match module {
        BarModule::Battery => {
            let m = &modules.battery;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Bluetooth => {
            let m = &modules.bluetooth;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Brightness => {
            let m = &modules.brightness;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Cava => {
            let m = &modules.cava;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Clock => {
            let m = &modules.clock;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Cpu => {
            let m = &modules.cpu;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Dashboard => {
            let m = &modules.dashboard;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Hyprsunset => {
            let m = &modules.hyprsunset;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::IdleInhibit => {
            let m = &modules.idle_inhibit;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::KeybindMode => {
            let m = &modules.keybind_mode;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::KeyboardInput => {
            let m = &modules.keyboard_input;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Media => {
            let m = &modules.media;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Microphone => {
            let m = &modules.microphone;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Netstat => {
            let m = &modules.netstat;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Network => {
            let m = &modules.network;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Notifications => {
            let m = &modules.notifications;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Power => {
            let m = &modules.power;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Ram => {
            let m = &modules.ram;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Storage => {
            let m = &modules.storage;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Volume => {
            let m = &modules.volume;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::Weather => {
            let m = &modules.weather;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::WindowTitle => {
            let m = &modules.window_title;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::WorldClock => {
            let m = &modules.world_clock;
            vec![
                m.left_click.get(),
                m.right_click.get(),
                m.middle_click.get(),
                m.scroll_up.get(),
                m.scroll_down.get(),
            ]
        }
        BarModule::MangoWorkspaces => translate_workspace_clicks_mango(modules),
        BarModule::NiriWorkspaces => translate_workspace_clicks_niri(modules),
        BarModule::HyprlandWorkspaces | BarModule::SwayWorkspaces => Vec::new(),
        BarModule::Custom(id) => {
            let definitions = modules.custom.get();
            let Some(def) = definitions.iter().find(|d| d.id == *id) else {
                return Vec::new();
            };
            vec![
                def.left_click.clone(),
                def.right_click.clone(),
                def.middle_click.clone(),
                def.scroll_up.clone(),
                def.scroll_down.clone(),
            ]
        }
        BarModule::Separator | BarModule::Systray | BarModule::Updates => Vec::new(),
    }
}

fn translate_workspace_clicks_mango(
    modules: &wayle_config::schemas::modules::ModulesConfig,
) -> Vec<ClickAction> {
    let m = &modules.mango_workspaces;
    [
        m.left_click.get(),
        m.right_click.get(),
        m.middle_click.get(),
        m.scroll_up.get(),
        m.scroll_down.get(),
    ]
    .into_iter()
    .map(workspace_to_click)
    .collect()
}

fn translate_workspace_clicks_niri(
    modules: &wayle_config::schemas::modules::ModulesConfig,
) -> Vec<ClickAction> {
    let m: &NiriWorkspacesConfig = &modules.niri_workspaces;
    [
        m.left_click.get(),
        m.right_click.get(),
        m.middle_click.get(),
        m.scroll_up.get(),
        m.scroll_down.get(),
    ]
    .into_iter()
    .map(workspace_to_click)
    .collect()
}

fn workspace_to_click(
    action: wayle_config::schemas::modules::WorkspaceClickAction,
) -> ClickAction {
    use wayle_config::schemas::modules::WorkspaceClickAction as Ws;
    match action {
        Ws::Dropdown(name) => ClickAction::Dropdown(name),
        Ws::Shell(cmd) => ClickAction::Shell(cmd),
        Ws::None
        | Ws::FocusWorkspace
        | Ws::FocusNext
        | Ws::FocusPrevious
        | Ws::FocusLast => ClickAction::None,
    }
}
