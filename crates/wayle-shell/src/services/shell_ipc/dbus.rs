//! D-Bus interface adapter for shell IPC.

use zbus::{fdo, interface};

use super::{bar::BarVisibility, dropdown::DropdownDispatch, state::ShellIpcState};

/// D-Bus daemon that dispatches shell commands to domain handlers.
pub(crate) struct ShellIpcDaemon {
    bar: BarVisibility,
    dropdown: DropdownDispatch,
    state: ShellIpcState,
}

impl ShellIpcDaemon {
    pub(crate) fn new(state: ShellIpcState) -> Self {
        Self {
            bar: BarVisibility::new(state.clone()),
            dropdown: DropdownDispatch::new(state.clone()),
            state,
        }
    }
}

#[interface(name = "com.wayle.Shell1")]
impl ShellIpcDaemon {
    /// Hides the bar on a monitor. Empty string hides all bars.
    pub async fn bar_hide(&self, monitor: &str) {
        self.bar.hide(monitor);
    }

    /// Shows the bar on a monitor. Empty string shows all bars.
    pub async fn bar_show(&self, monitor: &str) {
        self.bar.show(monitor);
    }

    /// Toggles bar visibility on a monitor. Empty string toggles all.
    pub async fn bar_toggle(&self, monitor: &str) -> fdo::Result<()> {
        self.bar.toggle(monitor)
    }

    /// Opens a named dropdown. Empty `monitor` auto-selects (focused
    /// monitor, then first configured bar).
    pub async fn dropdown_show(&self, name: &str, monitor: &str) -> fdo::Result<()> {
        self.dropdown.show(name, monitor)
    }

    /// Toggles a named dropdown. Empty `monitor` auto-selects.
    pub async fn dropdown_toggle(&self, name: &str, monitor: &str) -> fdo::Result<()> {
        self.dropdown.toggle(name, monitor)
    }

    /// Closes a named dropdown. Empty `monitor` auto-selects.
    pub async fn dropdown_hide(&self, name: &str, monitor: &str) -> fdo::Result<()> {
        self.dropdown.hide(name, monitor)
    }

    /// Currently hidden monitor connectors.
    #[zbus(property)]
    pub async fn bar_hidden(&self) -> Vec<String> {
        let mut result: Vec<String> = self.state.hidden_bars.get().into_iter().collect();
        result.sort();
        result
    }

    /// All active monitor connectors.
    #[zbus(property)]
    pub async fn connectors(&self) -> Vec<String> {
        self.state.connectors.get()
    }
}
