use super::icon_radius::IconRadius;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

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
