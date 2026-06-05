mod anchors;
mod audio;
mod battery;
mod bluetooth;
mod brightness;
mod calendar;
mod dashboard;
mod dismiss_overlay;
mod idle;
mod media;
mod module_anchors;
mod network;
mod notification;
mod registry;
mod weather;

use wayle_config::ConfigProperty;

pub(crate) use self::{
    anchors::{DropdownAnchorRegistry, DropdownTarget, TargetKind},
    dismiss_overlay::DismissOverlay,
    module_anchors::click_actions_for,
    registry::{
        DropdownFactory, DropdownInstance, DropdownRegistry, dispatch_click, dispatch_click_widget,
        invoke_for_widget, require_service,
    },
};
use crate::shell::{bar::modules::compositor::Compositor, services::ShellServices};

pub(crate) fn scaled_dimension(base: f32, scale: f32) -> i32 {
    (base * scale).round() as i32
}

/// Resolves `bar.dropdown-autohide` with a compositor-aware default.
///
/// When the user has not set the value in either config or runtime, sway
/// gets `false` (manual dismissal path) and every other compositor gets
/// `true` (GTK's native autohide grab). An explicit setting in either
/// layer always wins. See the schema field doc for the underlying
/// gtk4-layer-shell / wlr-layer-shell focus conflict.
pub(crate) fn effective_dropdown_autohide(prop: &ConfigProperty<bool>) -> bool {
    if prop.config().is_some() || prop.runtime().is_some() {
        return prop.get();
    }
    !matches!(Compositor::detect(), Compositor::Sway)
}

macro_rules! register_dropdowns {
    ($($name:literal => $factory:ty),+ $(,)?) => {
        pub(crate) const DROPDOWN_NAMES: &[&str] = &[$($name),+];

        pub(crate) fn create(
            name: &str,
            services: &ShellServices,
        ) -> Option<DropdownInstance> {
            match name {
                $($name => <$factory as DropdownFactory>::create(services),)+
                _ => {
                    tracing::warn!(dropdown = name, "unknown dropdown type");
                    None
                }
            }
        }
    };
}

register_dropdowns! {
    "audio" => audio::Factory,
    "battery" => battery::Factory,
    "bluetooth" => bluetooth::Factory,
    "brightness" => brightness::Factory,
    "calendar" => calendar::Factory,
    "dashboard" => dashboard::Factory,
    "idle" => idle::Factory,
    "media" => media::Factory,
    "network" => network::Factory,
    "notification" => notification::Factory,
    "weather" => weather::Factory,
}
