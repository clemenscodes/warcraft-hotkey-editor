use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PortraitIconView {
    pub src: Option<String>,
    pub alt: String,
}

impl Layer for PortraitIconView {
    type Layer = PresentationLayer;
}

impl View for PortraitIconView {}
