use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitNameView {
    pub text: &'static str,
}

impl Layer for UnitNameView {
    type Layer = PresentationLayer;
}

impl View for UnitNameView {}
