use super::super::super::subject::MatchupSubject;
use super::view::MatchupLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
