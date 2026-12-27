use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ActiveHitPointsRegenGainView {
    pub text: String,
    pub mark: Option<&'static str>,
    pub condition: Option<&'static str>,
}

impl Layer for ActiveHitPointsRegenGainView {
    type Layer = PresentationLayer;
}

impl View for ActiveHitPointsRegenGainView {}
