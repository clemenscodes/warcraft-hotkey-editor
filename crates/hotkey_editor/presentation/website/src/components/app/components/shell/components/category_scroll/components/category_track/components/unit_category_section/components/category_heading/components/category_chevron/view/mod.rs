use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryChevronView {
    pub collapse_state: bool,
}

impl Layer for CategoryChevronView {
    type Layer = PresentationLayer;
}

impl View for CategoryChevronView {}
