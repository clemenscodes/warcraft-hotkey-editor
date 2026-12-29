use super::super::super::super::super::subject::MatchupSubject;
use super::view::NeutralMatchupView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct NeutralMatchupModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
}

impl From<&NeutralMatchupView> for NeutralMatchupModel {
    fn from(view: &NeutralMatchupView) -> Self {
        let NeutralMatchupView {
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

impl Layer for NeutralMatchupModel {
    type Layer = PresentationLayer;
}

impl Model for NeutralMatchupModel {
    type View = NeutralMatchupView;
}
