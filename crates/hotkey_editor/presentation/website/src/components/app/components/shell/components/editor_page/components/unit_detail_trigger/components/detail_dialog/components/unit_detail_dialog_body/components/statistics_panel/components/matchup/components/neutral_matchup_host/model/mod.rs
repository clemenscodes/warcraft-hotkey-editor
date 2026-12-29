use super::super::super::subject::MatchupSubject;
use super::view::NeutralMatchupHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct NeutralMatchupHostModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
}

impl From<&NeutralMatchupHostView> for NeutralMatchupHostModel {
    fn from(view: &NeutralMatchupHostView) -> Self {
        let NeutralMatchupHostView {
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

impl Layer for NeutralMatchupHostModel {
    type Layer = PresentationLayer;
}

impl Model for NeutralMatchupHostModel {
    type View = NeutralMatchupHostView;
}
