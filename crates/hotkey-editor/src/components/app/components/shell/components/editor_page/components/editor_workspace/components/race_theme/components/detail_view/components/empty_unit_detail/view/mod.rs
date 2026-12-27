use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct EmptyUnitDetailView {
    pub message: String,
}

impl Layer for EmptyUnitDetailView {
    type Layer = PresentationLayer;
}

impl View for EmptyUnitDetailView {}
