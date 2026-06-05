use super::{IdleDropdown, helpers};
use crate::i18n::t;

impl IdleDropdown {
    pub(super) fn state_label(&self) -> String {
        if self.active {
            t!("dropdown-idle-state-active")
        } else {
            t!("dropdown-idle-state-inactive")
        }
    }

    pub(super) fn duration_label(&self) -> String {
        helpers::format_duration_mins(self.duration_mins)
    }

    pub(super) fn remaining_label(&self) -> String {
        if !self.active {
            return String::from("\u{2014}");
        }
        match self.remaining_secs {
            Some(secs) => helpers::format_remaining(secs),
            None => String::from("\u{221e}"),
        }
    }

    /// Sets duration and ensures the inhibitor is active.
    ///
    /// `state.set_duration` already restarts the timer when active, but does
    /// nothing visible when inactive. Picking a duration is a clear "turn it
    /// on" gesture, so enable as well.
    pub(super) fn apply_duration(&self, minutes: u32) {
        self.state.set_duration(minutes);
        if !self.active {
            self.state.enable(false);
        }
    }
}
