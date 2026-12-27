use super::icon_radius::IconRadius;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FramedIconView {
    pub src: Option<String>,
    pub alt: String,
    pub radius: IconRadius,
    pub hover_glow: bool,
    pub placeholder: bool,
}

impl Layer for FramedIconView {
    type Layer = PresentationLayer;
}

impl View for FramedIconView {}
