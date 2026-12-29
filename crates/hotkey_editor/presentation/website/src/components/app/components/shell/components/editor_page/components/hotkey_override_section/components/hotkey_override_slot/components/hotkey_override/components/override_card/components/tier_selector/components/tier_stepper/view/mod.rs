use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct TierStepperView {
    pub label: String,
    pub previous_handler: EventHandler<()>,
    pub next_handler: EventHandler<()>,
}

impl Layer for TierStepperView {
    type Layer = PresentationLayer;
}

impl View for TierStepperView {}
