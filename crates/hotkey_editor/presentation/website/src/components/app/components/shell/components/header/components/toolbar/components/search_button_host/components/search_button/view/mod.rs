use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SearchButtonView {
    pub expansion_state: Option<bool>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for SearchButtonView {
    type Layer = PresentationLayer;
}

impl View for SearchButtonView {}
