//! Bar item factory for creating modules and groups.

use std::rc::Rc;

use gtk::prelude::*;
use relm4::prelude::*;
use wayle_config::schemas::bar::{BarItem, BarModule, ModuleRef};
use wayle_widgets::prelude::BarSettings;

use crate::shell::{
    bar::{
        dropdowns::{self, DropdownAnchorRegistry, DropdownRegistry},
        modules::{ModuleInstance, create_module},
    },
    services::ShellServices,
};

pub(crate) struct BarItemFactoryInit {
    pub(crate) item: BarItem,
    pub(crate) settings: BarSettings,
    pub(crate) services: ShellServices,
    pub(crate) dropdowns: Rc<DropdownRegistry>,
    pub(crate) anchors: Rc<DropdownAnchorRegistry>,
    pub(crate) connector: String,
}

pub(crate) struct BarItemFactory {
    item: BarItem,
    settings: BarSettings,
    services: ShellServices,
    #[allow(dead_code)]
    dropdowns: Rc<DropdownRegistry>,
    anchors: Rc<DropdownAnchorRegistry>,
    connector: String,
    modules: Vec<(ModuleInstance, BarModule)>,
}

#[relm4::factory(pub(crate))]
impl FactoryComponent for BarItemFactory {
    type Init = BarItemFactoryInit;
    type Input = ();
    type Output = ();
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "bar-item",
        }
    }

    fn init_model(init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        let module_refs: Vec<&ModuleRef> = match &init.item {
            BarItem::Module(module) => vec![module],
            BarItem::Group(group) => group.modules.iter().collect(),
        };

        let modules: Vec<(ModuleInstance, BarModule)> = module_refs
            .into_iter()
            .filter_map(|module_ref| {
                let instance = create_module(
                    module_ref,
                    &init.settings,
                    &init.services,
                    &init.dropdowns,
                    &init.anchors,
                    &init.connector,
                )?;
                Some((instance, module_ref.module().clone()))
            })
            .collect();

        Self {
            item: init.item,
            settings: init.settings,
            services: init.services,
            dropdowns: init.dropdowns,
            anchors: init.anchors,
            connector: init.connector,
            modules,
        }
    }

    fn init_widgets(
        &mut self,
        _index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &<Self::ParentWidget as relm4::factory::FactoryView>::ReturnedWidget,
        _sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();

        let orientation = if self.settings.is_vertical.get() {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        };
        root.set_orientation(orientation);

        if let BarItem::Group(group) = &self.item {
            root.set_widget_name(&group.name);
            root.add_css_class("bar-group");
        }

        let config = self.services.config.config();
        for (instance, module) in &self.modules {
            let widget = instance.controller.widget();
            widget.add_css_class("module");
            if let Some(class) = &instance.class {
                widget.add_css_class(class);
            }
            root.append(widget);

            let actions = dropdowns::click_actions_for(module, config);
            if !actions.is_empty() {
                self.anchors
                    .register_action_anchors(&self.connector, widget, &actions);
            }

            let container = root.clone();
            widget.connect_notify_local(Some("visible"), move |_, _| {
                sync_container_visibility(&container);
            });
        }

        sync_container_visibility(&root);

        widgets
    }
}

impl BarItemFactory {
    pub(crate) fn matches(&self, item: &BarItem) -> bool {
        self.item == *item
    }
}

fn sync_container_visibility(container: &gtk::Box) {
    let has_visible_child = container
        .observe_children()
        .into_iter()
        .filter_map(|obj| obj.ok()?.downcast::<gtk::Widget>().ok())
        .any(|widget| widget.get_visible());

    container.set_visible(has_visible_child);
}
