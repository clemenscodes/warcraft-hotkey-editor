use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitDescriptionView {
    pub text: String,
}

impl Layer for UnitDescriptionView {
    type Layer = PresentationLayer;
}

impl View for UnitDescriptionView {}
