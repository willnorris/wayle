use crate::cli::{
    CliAction,
    panel::proxy::{format_ipc_error, shell_ipc_proxy},
};

pub async fn execute(name: String, monitor: Option<String>) -> CliAction {
    let (_connection, proxy) = shell_ipc_proxy().await?;
    let monitor = monitor.as_deref().unwrap_or("");

    proxy
        .dropdown_toggle(&name, monitor)
        .await
        .map_err(|err| format_ipc_error("toggle dropdown", err))?;

    if monitor.is_empty() {
        println!("Dropdown '{name}' toggled");
    } else {
        println!("Dropdown '{name}' toggled on {monitor}");
    }

    Ok(())
}
