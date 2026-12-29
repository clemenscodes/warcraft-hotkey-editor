use dioxus::prelude::Props;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::data::HelpSegment;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpWorkflowView {
    pub steps: &'static [&'static [HelpSegment]],
}

impl Layer for HelpWorkflowView {
    type Layer = PresentationLayer;
}

impl View for HelpWorkflowView {}
