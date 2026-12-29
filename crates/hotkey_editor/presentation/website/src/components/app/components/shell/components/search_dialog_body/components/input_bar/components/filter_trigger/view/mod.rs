use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FilterTriggerView {
    pub activity: bool,
    pub count: usize,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for FilterTriggerView {
    type Layer = PresentationLayer;
}

impl View for FilterTriggerView {}
