//! Dropdown control commands.

/// Dropdown command definitions.
pub mod commands;
mod hide;
mod show;
mod toggle;

use commands::DropdownCommands;

use crate::cli::CliAction;

/// Executes dropdown control commands.
///
/// # Errors
///
/// Returns error if the command execution fails.
pub async fn execute(command: DropdownCommands) -> CliAction {
    match command {
        DropdownCommands::Show { name, monitor } => show::execute(name, monitor).await,
        DropdownCommands::Toggle { name, monitor } => toggle::execute(name, monitor).await,
        DropdownCommands::Hide { name, monitor } => hide::execute(name, monitor).await,
    }
}
