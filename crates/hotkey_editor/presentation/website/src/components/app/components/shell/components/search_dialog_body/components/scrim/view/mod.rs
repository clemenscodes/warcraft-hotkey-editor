use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ScrimView {
    pub click_handler: EventHandler<MouseEvent>,
    pub departure_state: bool,
}

impl Layer for ScrimView {
    type Layer = PresentationLayer;
}

impl View for ScrimView {}
