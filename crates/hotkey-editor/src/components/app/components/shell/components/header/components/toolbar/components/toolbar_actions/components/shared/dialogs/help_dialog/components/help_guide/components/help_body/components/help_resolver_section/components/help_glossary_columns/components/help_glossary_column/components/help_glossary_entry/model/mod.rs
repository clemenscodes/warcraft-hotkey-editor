use super::view::HelpGlossaryEntryView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpGlossaryItem;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpGlossaryEntryModel {
    pub item: HelpGlossaryItem,
}

impl From<&HelpGlossaryEntryView> for HelpGlossaryEntryModel {
    fn from(view: &HelpGlossaryEntryView) -> Self {
        let HelpGlossaryEntryView { item } = view.clone();
        Self { item }
    }
}

impl Layer for HelpGlossaryEntryModel {
    type Layer = PresentationLayer;
}

impl Model for HelpGlossaryEntryModel {
    type View = HelpGlossaryEntryView;
}
