//! Reactive state for shell IPC.

use std::collections::HashSet;

use wayle_core::Property;

/// Shared reactive state exposed to shell components via `ShellIpcService`.
///
/// Bar watchers subscribe to these properties to react to IPC commands.
#[derive(Clone)]
pub struct ShellIpcState {
    /// Connectors whose bars are currently hidden via CLI.
    pub hidden_bars: Property<HashSet<String>>,

    /// All active monitor connectors. Updated by the shell when bars are
    /// created or destroyed.
    pub connectors: Property<Vec<String>>,

    /// Latest dropdown command from IPC. Carries an incrementing sequence
    /// number so identical commands still fire watchers.
    pub dropdown_command: Property<Option<DropdownCommand>>,
}

impl ShellIpcState {
    pub(crate) fn new() -> Self {
        Self {
            hidden_bars: Property::new(HashSet::new()),
            connectors: Property::new(Vec::new()),
            dropdown_command: Property::new(None),
        }
    }
}

/// Show, toggle, or hide variants for a dropdown CLI command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownCommandKind {
    /// Open the dropdown if it isn't already open.
    Show,
    /// Toggle the dropdown open/closed.
    Toggle,
    /// Close the dropdown if it is open.
    Hide,
}

/// A single dropdown CLI invocation, broadcast to the shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropdownCommand {
    /// Monotonic sequence number to distinguish identical commands.
    pub seq: u64,
    /// Dropdown name (e.g. "audio").
    pub name: String,
    /// Monitor connector to target, or empty for auto-select.
    pub monitor: String,
    /// What action to perform.
    pub kind: DropdownCommandKind,
}
