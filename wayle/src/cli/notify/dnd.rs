use super::commands::DndAction;
use super::proxy::{connect, format_error};
use crate::cli::CliAction;

/// Executes the dnd command.
///
/// # Errors
/// Returns error if D-Bus communication fails.
pub async fn execute(action: Option<DndAction>) -> CliAction {
    let (_connection, proxy) = connect().await?;

    match action {
        Some(DndAction::On) => proxy
            .set_dnd(true)
            .await
            .map_err(|e| format_error("enable DND", e))?,
        Some(DndAction::Off) => proxy
            .set_dnd(false)
            .await
            .map_err(|e| format_error("disable DND", e))?,
        None => proxy
            .toggle_dnd()
            .await
            .map_err(|e| format_error("toggle DND", e))?,
    }

    let dnd = proxy
        .dnd()
        .await
        .map_err(|e| format_error("get DND state", e))?;

    if dnd {
        println!("Do Not Disturb: enabled");
    } else {
        println!("Do Not Disturb: disabled");
    }

    Ok(())
}
