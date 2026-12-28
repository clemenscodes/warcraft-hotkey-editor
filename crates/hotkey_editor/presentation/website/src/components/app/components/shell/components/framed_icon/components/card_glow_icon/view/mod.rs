use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CardGlowIconView {
    pub source: Option<String>,
    #[props(into)]
    pub alternative: String,
}

impl Layer for CardGlowIconView {
    type Layer = PresentationLayer;
}

impl View for CardGlowIconView {}
