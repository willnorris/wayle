use relm4::prelude::*;

use super::{IdleDropdown, messages::IdleDropdownInit};
use crate::shell::{
    bar::dropdowns::{DropdownFactory, DropdownInstance},
    services::ShellServices,
};

pub(crate) struct Factory;

impl DropdownFactory for Factory {
    fn create(services: &ShellServices) -> Option<DropdownInstance> {
        let init = IdleDropdownInit {
            idle_inhibit: services.idle_inhibit.clone(),
            config: services.config.clone(),
        };
        let controller = IdleDropdown::builder().launch(init).detach();

        let popover = controller.widget().clone();
        Some(DropdownInstance::new(popover, Box::new(controller)))
    }
}
