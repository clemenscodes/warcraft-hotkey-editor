use super::state::MatchupStrength;
use super::subject::MatchupSubject;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MatchupView {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
    pub strength: MatchupStrength,
}

impl Layer for MatchupView {
    type Layer = PresentationLayer;
}

impl View for MatchupView {}
