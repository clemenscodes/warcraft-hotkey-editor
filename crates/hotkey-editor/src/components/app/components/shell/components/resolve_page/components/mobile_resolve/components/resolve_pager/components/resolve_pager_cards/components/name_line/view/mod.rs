use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct NameLineView {
    pub text: String,
    pub is_link: bool,
}

impl Layer for NameLineView {
    type Layer = PresentationLayer;
}

impl View for NameLineView {}
