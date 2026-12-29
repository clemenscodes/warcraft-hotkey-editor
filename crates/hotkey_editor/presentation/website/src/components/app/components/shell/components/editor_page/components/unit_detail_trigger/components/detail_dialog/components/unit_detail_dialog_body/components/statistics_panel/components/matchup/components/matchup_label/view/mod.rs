use super::super::super::subject::MatchupSubject;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MatchupLabelView {
    pub subject: MatchupSubject,
}

impl Layer for MatchupLabelView {
    type Layer = PresentationLayer;
}

impl View for MatchupLabelView {}
