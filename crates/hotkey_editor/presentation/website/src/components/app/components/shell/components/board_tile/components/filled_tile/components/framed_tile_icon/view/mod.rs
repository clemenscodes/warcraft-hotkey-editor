use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FramedTileIconView {
    pub source: Option<String>,
    pub alternative: String,
}

impl Layer for FramedTileIconView {
    type Layer = PresentationLayer;
}

impl View for FramedTileIconView {}
