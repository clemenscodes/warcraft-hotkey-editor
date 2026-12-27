use super::view::HelpGlossaryColumnsView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::data::HelpGlossaryItem;
use dioxus::prelude::{Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpGlossaryColumnsModel {
    pub columns: &'static [&'static [HelpGlossaryItem]],
}

impl From<&HelpGlossaryColumnsView> for HelpGlossaryColumnsModel {
    fn from(view: &HelpGlossaryColumnsView) -> Self {
        let HelpGlossaryColumnsView { columns } = view.clone();
        Self { columns }
    }
}

impl Layer for HelpGlossaryColumnsModel {
    type Layer = PresentationLayer;
}

impl Model for HelpGlossaryColumnsModel {
    type View = HelpGlossaryColumnsView;
}
