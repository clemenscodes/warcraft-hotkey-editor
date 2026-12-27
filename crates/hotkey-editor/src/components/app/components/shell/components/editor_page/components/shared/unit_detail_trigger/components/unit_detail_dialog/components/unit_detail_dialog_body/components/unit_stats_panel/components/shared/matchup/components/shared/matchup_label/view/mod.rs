use super::super::super::super::subject::MatchupSubject;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MatchupLabelView {
    pub subject: MatchupSubject,
}

impl Layer for MatchupLabelView {
    type Layer = PresentationLayer;
}

impl View for MatchupLabelView {}
