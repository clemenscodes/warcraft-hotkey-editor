use super::icon_radius::IconRadius;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FramedIconView {
    pub source: Option<String>,
    #[props(into)]
    pub alternative: String,
    pub radius: IconRadius,
    pub hover_glow: bool,
    pub placeholder: bool,
}

impl Layer for FramedIconView {
    type Layer = PresentationLayer;
}

impl View for FramedIconView {}
