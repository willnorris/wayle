use clap::Subcommand;

/// Dropdown control subcommands.
#[derive(Subcommand, Debug)]
pub enum DropdownCommands {
    /// Open a dropdown
    Show {
        /// Dropdown name (e.g. "audio", "battery", "network").
        name: String,
        /// Target monitor connector. Omit to auto-select (focused monitor,
        /// then the first bar configured for this dropdown).
        #[arg(long)]
        monitor: Option<String>,
    },

    /// Toggle a dropdown open/closed
    Toggle {
        /// Dropdown name (e.g. "audio", "battery", "network").
        name: String,
        /// Target monitor connector. Omit to auto-select.
        #[arg(long)]
        monitor: Option<String>,
    },

    /// Close a dropdown
    Hide {
        /// Dropdown name (e.g. "audio", "battery", "network").
        name: String,
        /// Target monitor connector. Omit to auto-select.
        #[arg(long)]
        monitor: Option<String>,
    },
}
