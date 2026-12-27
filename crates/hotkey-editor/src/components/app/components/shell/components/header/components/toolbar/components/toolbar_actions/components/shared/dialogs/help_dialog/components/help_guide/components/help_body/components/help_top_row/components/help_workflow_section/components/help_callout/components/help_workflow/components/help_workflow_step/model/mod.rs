use super::view::HelpWorkflowStepView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpSegment;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpWorkflowStepModel {
    pub segments: &'static [HelpSegment],
}

impl From<&HelpWorkflowStepView> for HelpWorkflowStepModel {
    fn from(view: &HelpWorkflowStepView) -> Self {
        let HelpWorkflowStepView { segments } = view.clone();
        Self { segments }
    }
}

impl Layer for HelpWorkflowStepModel {
    type Layer = PresentationLayer;
}

impl Model for HelpWorkflowStepModel {
    type View = HelpWorkflowStepView;
}
