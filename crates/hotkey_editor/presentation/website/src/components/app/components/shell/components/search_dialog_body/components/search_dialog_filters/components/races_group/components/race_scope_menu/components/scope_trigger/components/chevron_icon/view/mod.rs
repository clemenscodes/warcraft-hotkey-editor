use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ChevronIconView {
    pub open_state: bool,
}

impl Layer for ChevronIconView {
    type Layer = PresentationLayer;
}

impl View for ChevronIconView {}
