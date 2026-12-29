use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryHeadingView {
    #[props(into)]
    pub label: String,
    pub collapse_state: bool,
    pub toggle_handler: EventHandler<MouseEvent>,
}

impl Layer for CategoryHeadingView {
    type Layer = PresentationLayer;
}

impl View for CategoryHeadingView {}
