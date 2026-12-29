use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SelectionRingView {
    pub selection: bool,
}

impl Layer for SelectionRingView {
    type Layer = PresentationLayer;
}

impl View for SelectionRingView {}
