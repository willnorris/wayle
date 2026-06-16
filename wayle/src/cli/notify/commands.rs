use clap::Subcommand;

/// Notification control subcommands.
#[derive(Subcommand, Debug)]
pub enum NotifyCommands {
    /// List all notifications
    List,

    /// Dismiss a notification by ID
    Dismiss {
        /// Notification ID to dismiss
        #[arg(value_name = "ID")]
        id: u32,
    },

    /// Dismiss all notifications
    DismissAll,

    /// Control Do Not Disturb mode (toggles when no action given)
    Dnd {
        /// Action to perform; omit to toggle.
        #[command(subcommand)]
        action: Option<DndAction>,
    },

    /// Show notification status
    Status,
}

/// Do Not Disturb actions.
#[derive(Subcommand, Debug)]
pub enum DndAction {
    /// Enable Do Not Disturb mode
    On,

    /// Disable Do Not Disturb mode
    Off,
}
