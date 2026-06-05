use std::sync::Arc;

use relm4::ComponentSender;
use wayle_config::ConfigService;
use wayle_widgets::watch;

use super::{IdleDropdown, messages::IdleDropdownCmd};
use crate::services::idle_inhibit::IdleInhibitState;

pub(super) fn spawn(
    sender: &ComponentSender<IdleDropdown>,
    state: &IdleInhibitState,
    config: &Arc<ConfigService>,
) {
    let active = state.active.clone();
    watch!(sender, [active.watch()], |out| {
        let _ = out.send(IdleDropdownCmd::ActiveChanged(active.get()));
    });

    let duration_mins = state.duration_mins.clone();
    watch!(sender, [duration_mins.watch()], |out| {
        let _ = out.send(IdleDropdownCmd::DurationChanged(duration_mins.get()));
    });

    let remaining_secs = state.remaining_secs.clone();
    watch!(sender, [remaining_secs.watch()], |out| {
        let _ = out.send(IdleDropdownCmd::RemainingChanged(remaining_secs.get()));
    });

    let scale = config.config().styling.scale.clone();
    watch!(sender, [scale.watch()], |out| {
        let _ = out.send(IdleDropdownCmd::ScaleChanged(scale.get().value()));
    });
}
