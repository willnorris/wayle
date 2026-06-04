//! Dropdown command dispatch.
//!
//! Validates IPC dropdown invocations and publishes them via
//! [`ShellIpcState::dropdown_command`] for the shell to consume.

use std::sync::atomic::{AtomicU64, Ordering};

use tracing::{instrument, warn};
use zbus::fdo;

use super::state::{DropdownCommand, DropdownCommandKind, ShellIpcState};

/// Validates dropdown invocations and bumps the shared command property.
pub(crate) struct DropdownDispatch {
    state: ShellIpcState,
    next_seq: AtomicU64,
}

impl DropdownDispatch {
    pub(crate) fn new(state: ShellIpcState) -> Self {
        Self {
            state,
            next_seq: AtomicU64::new(1),
        }
    }

    #[instrument(skip(self), fields(name, monitor))]
    pub(crate) fn show(&self, name: &str, monitor: &str) -> fdo::Result<()> {
        self.dispatch(name, monitor, DropdownCommandKind::Show)
    }

    #[instrument(skip(self), fields(name, monitor))]
    pub(crate) fn toggle(&self, name: &str, monitor: &str) -> fdo::Result<()> {
        self.dispatch(name, monitor, DropdownCommandKind::Toggle)
    }

    #[instrument(skip(self), fields(name, monitor))]
    pub(crate) fn hide(&self, name: &str, monitor: &str) -> fdo::Result<()> {
        self.dispatch(name, monitor, DropdownCommandKind::Hide)
    }

    fn dispatch(&self, name: &str, monitor: &str, kind: DropdownCommandKind) -> fdo::Result<()> {
        if name.is_empty() {
            return Err(fdo::Error::InvalidArgs(
                "dropdown name must not be empty".into(),
            ));
        }

        if !monitor.is_empty() && !self.is_known_connector(monitor) {
            warn!(monitor, "unknown connector, rejecting dropdown command");
            return Err(fdo::Error::InvalidArgs(format!(
                "unknown monitor connector: {monitor}"
            )));
        }

        let seq = self.next_seq.fetch_add(1, Ordering::Relaxed);
        let command = DropdownCommand {
            seq,
            name: name.to_owned(),
            monitor: monitor.to_owned(),
            kind,
        };
        self.state.dropdown_command.replace(Some(command));

        Ok(())
    }

    fn is_known_connector(&self, monitor: &str) -> bool {
        self.state
            .connectors
            .get()
            .iter()
            .any(|connector| connector == monitor)
    }
}
