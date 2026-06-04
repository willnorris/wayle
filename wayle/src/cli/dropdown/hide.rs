use crate::cli::{
    CliAction,
    panel::proxy::{format_ipc_error, shell_ipc_proxy},
};

pub async fn execute(name: String, monitor: Option<String>) -> CliAction {
    let (_connection, proxy) = shell_ipc_proxy().await?;
    let monitor = monitor.as_deref().unwrap_or("");

    proxy
        .dropdown_hide(&name, monitor)
        .await
        .map_err(|err| format_ipc_error("hide dropdown", err))?;

    if monitor.is_empty() {
        println!("Dropdown '{name}' hidden");
    } else {
        println!("Dropdown '{name}' hidden on {monitor}");
    }

    Ok(())
}
