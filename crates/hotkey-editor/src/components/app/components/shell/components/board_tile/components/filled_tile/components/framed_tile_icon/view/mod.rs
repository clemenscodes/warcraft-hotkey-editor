use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FramedTileIconView {
    pub src: Option<String>,
    pub alt: String,
}

impl Layer for FramedTileIconView {
    type Layer = PresentationLayer;
}

impl View for FramedTileIconView {}
