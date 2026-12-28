use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryChevronView {
    pub collapse_state: bool,
}

impl Layer for CategoryChevronView {
    type Layer = PresentationLayer;
}

impl View for CategoryChevronView {}
