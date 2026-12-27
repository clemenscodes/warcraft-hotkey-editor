use super::super::super::super::super::subject::MatchupSubject;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct NeutralMatchupView {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
}

impl Layer for NeutralMatchupView {
    type Layer = PresentationLayer;
}

impl View for NeutralMatchupView {}
