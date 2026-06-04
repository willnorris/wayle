use std::rc::Rc;

use relm4::prelude::*;
use wayle_widgets::prelude::BarSettings;

use super::{SwayWorkspaces, SwayWorkspacesInit};
use crate::shell::{
    bar::{
        dropdowns::DropdownRegistry,
        modules::registry::{ModuleFactory, ModuleInstance, dynamic_controller, require_sway},
    },
    services::ShellServices,
};

pub(crate) struct Factory;

impl ModuleFactory for Factory {
    fn create(
        settings: &BarSettings,
        services: &ShellServices,
        _dropdowns: &Rc<DropdownRegistry>,
        class: Option<String>,
    ) -> Option<ModuleInstance> {
        if !require_sway("sway-workspaces") {
            return None;
        }

        let init = SwayWorkspacesInit {
            settings: settings.clone(),
            sway: services.sway.clone(),
            config: services.config.clone(),
        };
        let controller = dynamic_controller(SwayWorkspaces::builder().launch(init).detach());
        Some(ModuleInstance { controller, class })
    }
}
