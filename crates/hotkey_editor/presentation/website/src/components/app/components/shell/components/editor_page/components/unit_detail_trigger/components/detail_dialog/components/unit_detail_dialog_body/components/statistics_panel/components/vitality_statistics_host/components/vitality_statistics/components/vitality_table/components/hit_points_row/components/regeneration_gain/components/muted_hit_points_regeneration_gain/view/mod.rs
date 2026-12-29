use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MutedHitPointsRegenerationGainView {
    #[props(into)]
    pub text: String,
    pub mark: Option<&'static str>,
    pub condition: Option<&'static str>,
}

impl Layer for MutedHitPointsRegenerationGainView {
    type Layer = PresentationLayer;
}

impl View for MutedHitPointsRegenerationGainView {}
