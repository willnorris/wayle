//! Sway implementation of [`FocusedWindowSource`].
//!
//! `SwayService` already maintains the focused view as a single reactive
//! [`Property`], so the source just adapts it to the trait — mirroring the
//! Mango shape.
//!
//! [`Property`]: wayle_core::Property

use std::sync::Arc;

use futures::{StreamExt, stream::BoxStream};
use wayle_sway::{FocusedWindow as SwayFocusedWindow, SwayService};

use super::{FocusedWindow, FocusedWindowSource};

pub(crate) struct SwayFocusedWindowSource {
    service: Arc<SwayService>,
}

impl SwayFocusedWindowSource {
    pub(crate) fn new(service: Arc<SwayService>) -> Self {
        Self { service }
    }
}

impl FocusedWindowSource for SwayFocusedWindowSource {
    fn snapshot(&self) -> Option<FocusedWindow> {
        self.service.focused_window.get().map(focused_window_from)
    }

    fn changes(&self) -> BoxStream<'static, Option<FocusedWindow>> {
        let updates = self
            .service
            .focused_window
            .watch()
            .skip(1)
            .map(|focused| focused.map(focused_window_from));
        Box::pin(updates)
    }
}

fn focused_window_from(focused: SwayFocusedWindow) -> FocusedWindow {
    FocusedWindow {
        title: focused.title.unwrap_or_default(),
        app_id: focused.app_id.unwrap_or_default(),
    }
}
