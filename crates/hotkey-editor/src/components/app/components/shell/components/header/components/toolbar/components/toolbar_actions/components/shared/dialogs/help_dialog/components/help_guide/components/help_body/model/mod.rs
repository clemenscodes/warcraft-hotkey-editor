use super::view::HelpBodyView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpContent;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpBodyModel {
    pub content: HelpContent,
}

impl From<&HelpBodyView> for HelpBodyModel {
    fn from(view: &HelpBodyView) -> Self {
        let HelpBodyView { content } = view.clone();
        Self { content }
    }
}

impl Layer for HelpBodyModel {
    type Layer = PresentationLayer;
}

impl Model for HelpBodyModel {
    type View = HelpBodyView;
}
