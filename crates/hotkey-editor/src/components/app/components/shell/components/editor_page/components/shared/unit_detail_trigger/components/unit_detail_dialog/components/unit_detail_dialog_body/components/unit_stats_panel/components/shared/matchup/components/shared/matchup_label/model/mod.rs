use super::super::super::super::subject::MatchupSubject;
use super::view::MatchupLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MatchupLabelModel {
    pub subject: MatchupSubject,
}

impl From<&MatchupLabelView> for MatchupLabelModel {
    fn from(view: &MatchupLabelView) -> Self {
        let MatchupLabelView { subject } = view.clone();
        Self { subject }
    }
}

impl Layer for MatchupLabelModel {
    type Layer = PresentationLayer;
}

impl Model for MatchupLabelModel {
    type View = MatchupLabelView;
}
