use relm4::{gtk, gtk::prelude::*};
use wayle_config::schemas::modules::DisplayMode;

use super::{WORKSPACE_CUSTOM_ICON_CSS, WORKSPACE_LABEL_CSS, WorkspaceButton};
use crate::shell::bar::modules::sway_workspaces::helpers::{
    collect_button_css_classes, format_workspace_label, should_show_divider,
};

impl WorkspaceButton {
    pub fn id(&self) -> i64 {
        self.id
    }

    pub(super) fn current_css_classes(&self) -> Vec<&str> {
        collect_button_css_classes(
            &self.static_classes,
            &self.css_id_class,
            &self.css_name_class,
            self.state,
            self.is_urgent,
        )
    }

    pub(super) fn orientation(&self) -> gtk::Orientation {
        if self.is_vertical {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        }
    }

    pub(super) fn content_halign(&self) -> gtk::Align {
        if self.is_vertical {
            gtk::Align::Fill
        } else {
            gtk::Align::Center
        }
    }

    pub(super) fn content_valign(&self) -> gtk::Align {
        if self.is_vertical {
            gtk::Align::Center
        } else {
            gtk::Align::Fill
        }
    }

    pub(super) fn show_divider(&self) -> bool {
        should_show_divider(self.show_app_icons, &self.divider, self.display_mode)
    }

    fn label_text(&self) -> String {
        self.mapped_label
            .clone()
            .unwrap_or_else(|| format_workspace_label(&self.name, self.label_use_name))
    }

    pub(super) fn populate_identity(&self, container: &gtk::Box) {
        match self.display_mode {
            DisplayMode::Label => {
                let label_text = self.label_text();
                let label = gtk::Label::builder()
                    .label(&label_text)
                    .css_classes([WORKSPACE_LABEL_CSS])
                    .valign(gtk::Align::Center)
                    .build();
                container.append(&label);
            }
            DisplayMode::Icon => {
                let Some(ref icon_name) = self.mapped_icon else {
                    let label_text = self.label_text();
                    let label = gtk::Label::builder()
                        .label(&label_text)
                        .css_classes([WORKSPACE_LABEL_CSS])
                        .valign(gtk::Align::Center)
                        .build();
                    container.append(&label);
                    return;
                };
                let image = gtk::Image::builder()
                    .icon_name(icon_name)
                    .css_classes([WORKSPACE_CUSTOM_ICON_CSS])
                    .valign(gtk::Align::Center)
                    .build();
                container.append(&image);
            }
            DisplayMode::None => {}
        }
    }
}
