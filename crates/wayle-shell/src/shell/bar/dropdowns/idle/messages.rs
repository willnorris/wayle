use std::sync::Arc;

use wayle_config::ConfigService;

use crate::services::idle_inhibit::IdleInhibitService;

pub(crate) struct IdleDropdownInit {
    pub idle_inhibit: Arc<IdleInhibitService>,
    pub config: Arc<ConfigService>,
}

#[derive(Debug)]
pub(crate) enum IdleDropdownInput {
    ToggleActive(bool),
    SetDuration(String),
    ExtendBy(u32),
    EnableIndefinite,
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug)]
pub(crate) enum IdleDropdownCmd {
    ActiveChanged(bool),
    DurationChanged(u32),
    RemainingChanged(Option<u32>),
    ScaleChanged(f32),
}
