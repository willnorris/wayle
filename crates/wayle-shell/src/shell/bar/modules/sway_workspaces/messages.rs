use std::sync::Arc;

use wayle_config::ConfigService;
use wayle_sway::SwayService;
use wayle_widgets::prelude::BarSettings;

pub(crate) struct SwayWorkspacesInit {
    pub settings: BarSettings,
    pub sway: Option<Arc<SwayService>>,
    pub config: Arc<ConfigService>,
}

#[derive(Debug)]
pub(crate) enum SwayWorkspacesMsg {
    /// User clicked a workspace button.
    WorkspaceClicked(i64),
    /// User scrolled up on a workspace button.
    ScrollUp,
    /// User scrolled down on a workspace button.
    ScrollDown,
}

#[derive(Debug)]
pub(crate) enum SwayWorkspacesCmd {
    /// Workspace list changed (add, remove, rename, move, urgent).
    WorkspacesChanged,
    /// Active (focused) workspace changed.
    ActiveWorkspaceChanged(Option<i64>),
    /// One or more workspaces' urgent state changed; restart blink as needed.
    UrgentChanged,
    /// Blink timer tick.
    BlinkTick,
    /// Any module config field changed.
    ConfigChanged,
}
