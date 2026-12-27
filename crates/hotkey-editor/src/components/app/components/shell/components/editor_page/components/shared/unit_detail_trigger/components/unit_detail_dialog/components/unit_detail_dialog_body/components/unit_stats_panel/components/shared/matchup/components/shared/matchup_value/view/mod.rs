use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MatchupValueView {
    pub multiplier: f32,
}

impl Layer for MatchupValueView {
    type Layer = PresentationLayer;
}

impl View for MatchupValueView {}
