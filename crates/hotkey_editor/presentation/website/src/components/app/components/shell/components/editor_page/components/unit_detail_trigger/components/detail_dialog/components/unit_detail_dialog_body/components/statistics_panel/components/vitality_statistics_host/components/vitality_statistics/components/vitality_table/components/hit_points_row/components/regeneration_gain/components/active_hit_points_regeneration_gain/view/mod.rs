use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveHitPointsRegenerationGainView {
    #[props(into)]
    pub text: String,
    pub mark: Option<&'static str>,
    pub condition: Option<&'static str>,
}

impl Layer for ActiveHitPointsRegenerationGainView {
    type Layer = PresentationLayer;
}

impl View for ActiveHitPointsRegenerationGainView {}
