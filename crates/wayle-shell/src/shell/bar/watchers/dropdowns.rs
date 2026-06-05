use std::sync::Arc;

use relm4::ComponentSender;
use tokio::sync::mpsc;
use wayle_config::{ConfigService, SubscribeChanges};

use crate::shell::bar::{Bar, BarCmd, dropdowns::effective_dropdown_autohide};

pub(crate) fn spawn(sender: &ComponentSender<Bar>, config_service: &Arc<ConfigService>) {
    let autohide_prop = config_service.config().bar.dropdown_autohide.clone();

    let (tx, mut rx) = mpsc::unbounded_channel();
    autohide_prop.subscribe_changes(tx);

    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);

        loop {
            tokio::select! {
                () = &mut shutdown_fut => break,
                Some(()) = rx.recv() => {
                    let value = effective_dropdown_autohide(&autohide_prop);
                    let _ = out.send(BarCmd::DropdownAutohideChanged(value));
                }
            }
        }
    });
}
