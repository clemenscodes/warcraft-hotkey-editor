use super::super::super::super::super::subject::MatchupSubject;
use super::view::StrongMatchupView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct StrongMatchupModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
}

impl From<&StrongMatchupView> for StrongMatchupModel {
    fn from(view: &StrongMatchupView) -> Self {
        let StrongMatchupView {
            subject,
            multiplier,
            title,
        } = view.clone();
        Self {
            subject,
            multiplier,
            title,
        }
    }
}

impl Layer for StrongMatchupModel {
    type Layer = PresentationLayer;
}

impl Model for StrongMatchupModel {
    type View = StrongMatchupView;
}
