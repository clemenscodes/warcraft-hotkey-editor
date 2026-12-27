use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct KindLabelView {
    pub text: String,
}

impl Layer for KindLabelView {
    type Layer = PresentationLayer;
}

impl View for KindLabelView {}
