use std::sync::Arc;

use gtk::prelude::*;
use gtk4_layer_shell::{Edge, LayerShell};
use relm4::{Component, ComponentController, gtk};
use tracing::debug;
use wayle_config::schemas::modules::notification::{PopupMonitor, PopupPosition, StackingOrder};
use wayle_notification::core::notification::Notification;

use super::{
    NotificationPopupHost,
    card::{CardInit, NotificationPopupCard},
};
use crate::shell::helpers::layer_shell::{
    apply_focused_monitor, apply_layer as apply_window_layer, apply_monitor_by_connector,
    apply_primary_monitor, reset_anchors,
};

impl NotificationPopupHost {
    /// Reconciles the card list with the current popup state.
    pub(super) fn reconcile(&mut self, popups: Vec<Arc<Notification>>, root: &gtk::Window) {
        let max_visible = self
            .config
            .config()
            .modules
            .notifications
            .popup_max_visible
            .get() as usize;

        let mut visible_popups = popups;
        visible_popups.truncate(max_visible);

        self.remove_stale_cards(&visible_popups);
        self.materialize_cards(&visible_popups);

        debug!(cards = self.cards.len(), "popup reconcile complete");

        let show = !visible_popups.is_empty();

        // Re-resolve the focused monitor only when the popup window first appears,
        // so a stack that is already on screen doesn't jump between monitors.
        if show && !root.is_visible() {
            let monitor = self
                .config
                .config()
                .modules
                .notifications
                .popup_monitor
                .get();
            if matches!(monitor, PopupMonitor::Focused) {
                apply_focused_monitor(root, self.sway.as_deref());
            }
        }

        root.set_visible(show);
    }

    /// Removes cards whose popup is gone, or whose `Arc<Notification>` no longer
    /// matches the active list (content was replaced — typically by a sync-tag
    /// hint reusing the same id). Card content is captured at init time, so the
    /// only way to surface updated content is to rebuild the card.
    fn remove_stale_cards(&mut self, active_popups: &[Arc<Notification>]) {
        let container = &self.card_container;
        self.cards.retain(|(stored_notif, controller)| {
            let still_valid = active_popups
                .iter()
                .any(|popup| Arc::ptr_eq(popup, stored_notif));

            if !still_valid {
                container.remove(controller.widget());
            }
            still_valid
        });
    }

    /// Builds cards for any popups not already represented, placing each one at
    /// the gtk position implied by its index in `popups` and the configured
    /// stacking order.
    fn materialize_cards(&mut self, popups: &[Arc<Notification>]) {
        let config = self.config.config();
        let notif_config = &config.modules.notifications;

        let hover_pause = notif_config.popup_hover_pause.get();
        let close_behavior = notif_config.popup_close_behavior.get();
        let urgency_bar = notif_config.popup_urgency_bar.get();
        let icon_source = notif_config.icon_source.get();
        let shadow = notif_config.popup_shadow.get();
        let stacking_order = notif_config.popup_stacking_order.get();
        let newest_first = matches!(stacking_order, StackingOrder::NewestFirst);

        for (idx, notif) in popups.iter().enumerate() {
            if self
                .cards
                .iter()
                .any(|(stored, _)| Arc::ptr_eq(stored, notif))
            {
                continue;
            }

            let controller = NotificationPopupCard::builder()
                .launch(CardInit {
                    notification: notif.clone(),
                    service: self.notification.clone(),
                    config: self.config.clone(),
                    hover_pause,
                    close_behavior,
                    urgency_bar,
                    icon_source,
                    shadow,
                })
                .detach();

            let anchor = self.anchor_widget_for(popups, idx, newest_first);
            self.card_container
                .insert_child_after(controller.widget(), anchor.as_ref());
            self.cards.push((notif.clone(), controller));
        }
    }

    /// Returns the gtk widget that should sit immediately before the new card
    /// for `popups[idx]`. `None` means prepend.
    fn anchor_widget_for(
        &self,
        popups: &[Arc<Notification>],
        idx: usize,
        newest_first: bool,
    ) -> Option<gtk::Widget> {
        // popups is ordered newest-first. With NewestFirst stacking the gtk
        // order matches popups directly, so a new card anchors after popups[idx-1].
        // With OldestFirst it's reversed — newer items are below older ones, so a
        // new card anchors after popups[idx+1] (the next-oldest visible card).
        let neighbor = if newest_first {
            idx.checked_sub(1).and_then(|i| popups.get(i))
        } else {
            popups.get(idx + 1)
        };

        neighbor.and_then(|sibling| {
            self.cards
                .iter()
                .find(|(stored, _)| Arc::ptr_eq(stored, sibling))
                .map(|(_, controller)| controller.widget().clone().upcast::<gtk::Widget>())
        })
    }

    /// Applies layer-shell anchors, margins, and monitor based on config.
    pub(super) fn apply_position(&self, root: &gtk::Window) {
        let config = self.config.config();
        let notif_config = &config.modules.notifications;
        let position = notif_config.popup_position.get();
        let scale = config.styling.scale.get().value();
        let mx = (notif_config.popup_margin_x.get().value() * scale) as i32;
        let my = (notif_config.popup_margin_y.get().value() * scale) as i32;

        reset_anchors(root);

        match position {
            PopupPosition::TopLeft => {
                root.set_anchor(Edge::Top, true);
                root.set_anchor(Edge::Left, true);
                root.set_margin(Edge::Top, my);
                root.set_margin(Edge::Left, mx);
            }

            PopupPosition::TopCenter => {
                root.set_anchor(Edge::Top, true);
                root.set_margin(Edge::Top, my);
            }

            PopupPosition::TopRight => {
                root.set_anchor(Edge::Top, true);
                root.set_anchor(Edge::Right, true);
                root.set_margin(Edge::Top, my);
                root.set_margin(Edge::Right, mx);
            }

            PopupPosition::BottomLeft => {
                root.set_anchor(Edge::Bottom, true);
                root.set_anchor(Edge::Left, true);
                root.set_margin(Edge::Bottom, my);
                root.set_margin(Edge::Left, mx);
            }

            PopupPosition::BottomCenter => {
                root.set_anchor(Edge::Bottom, true);
                root.set_margin(Edge::Bottom, my);
            }

            PopupPosition::BottomRight => {
                root.set_anchor(Edge::Bottom, true);
                root.set_anchor(Edge::Right, true);
                root.set_margin(Edge::Bottom, my);
                root.set_margin(Edge::Right, mx);
            }

            PopupPosition::CenterLeft => {
                root.set_anchor(Edge::Left, true);
                root.set_margin(Edge::Left, mx);
            }

            PopupPosition::CenterRight => {
                root.set_anchor(Edge::Right, true);
                root.set_margin(Edge::Right, mx);
            }
        }

        let monitor = notif_config.popup_monitor.get();

        match &monitor {
            PopupMonitor::Primary => {
                apply_primary_monitor(root);
            }
            PopupMonitor::Focused => {
                apply_focused_monitor(root, self.sway.as_deref());
            }
            PopupMonitor::Connector(name) => {
                apply_monitor_by_connector(root, name);
            }
        }
    }

    pub(super) fn apply_layer(&self, root: &gtk::Window) {
        let configured = self.config.config().modules.notifications.popup_layer.get();
        apply_window_layer(root, configured, &self.config);
    }
}
