use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MutedStatisticGainView {
    #[props(into)]
    pub text: String,
}

impl Layer for MutedStatisticGainView {
    type Layer = PresentationLayer;
}

impl View for MutedStatisticGainView {}
