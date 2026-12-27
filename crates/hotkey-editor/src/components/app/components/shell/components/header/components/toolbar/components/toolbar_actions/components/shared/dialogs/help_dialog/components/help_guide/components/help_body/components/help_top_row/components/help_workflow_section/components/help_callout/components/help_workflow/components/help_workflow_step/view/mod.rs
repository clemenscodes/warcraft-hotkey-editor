use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpSegment;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HelpWorkflowStepView {
    pub segments: &'static [HelpSegment],
}

impl Layer for HelpWorkflowStepView {
    type Layer = PresentationLayer;
}

impl View for HelpWorkflowStepView {}
