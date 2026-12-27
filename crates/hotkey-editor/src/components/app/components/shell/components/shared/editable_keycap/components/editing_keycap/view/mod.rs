use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct EditingKeycapView {
    pub label: String,
}

impl Layer for EditingKeycapView {
    type Layer = PresentationLayer;
}

impl View for EditingKeycapView {}
