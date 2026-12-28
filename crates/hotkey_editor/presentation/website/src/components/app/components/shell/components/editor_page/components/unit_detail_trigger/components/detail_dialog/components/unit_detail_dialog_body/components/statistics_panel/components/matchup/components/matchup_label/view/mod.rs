use super::super::super::subject::MatchupSubject;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MatchupLabelView {
    pub subject: MatchupSubject,
}

impl Layer for MatchupLabelView {
    type Layer = PresentationLayer;
}

impl View for MatchupLabelView {}
