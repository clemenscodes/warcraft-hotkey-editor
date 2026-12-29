use super::state::MatchupStrength;
use super::subject::MatchupSubject;
use super::view::MatchupView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MatchupModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
    pub strength: MatchupStrength,
}

impl From<&MatchupView> for MatchupModel {
    fn from(view: &MatchupView) -> Self {
        let MatchupView {
            subject,
            multiplier,
            title,
            strength,
        } = view.clone();
        Self {
            subject,
            multiplier,
            title,
            strength,
        }
    }
}

impl Layer for MatchupModel {
    type Layer = PresentationLayer;
}

impl Model for MatchupModel {
    type View = MatchupView;
}
