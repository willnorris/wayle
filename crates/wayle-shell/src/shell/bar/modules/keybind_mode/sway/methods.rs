use relm4::{ComponentController, gtk, gtk::prelude::*};
use wayle_widgets::{prelude::BarButtonInput, utils::force_window_resize};

use super::{SwayKeybindMode, helpers};

impl SwayKeybindMode {
    pub(super) fn update_display(&self, format: &str, root: &gtk::Box) {
        let auto_hide = self.config.config().modules.keybind_mode.auto_hide.get();

        let label = helpers::format_label(format, &self.current_mode);
        self.bar_button.emit(BarButtonInput::SetLabel(label));

        let visible = helpers::compute_visibility(&self.current_mode, auto_hide);
        if let Some(parent) = root.parent() {
            parent.set_visible(visible);
        }

        force_window_resize(root);
    }

    /// Sway starts in the `default` binding mode and there is no IPC query for
    /// the current mode — we observe transitions via the `Mode` event stream.
    /// Treat `default` as an empty mode so the shared helpers can hide it.
    pub(super) fn initial_mode() -> String {
        String::new()
    }
}
