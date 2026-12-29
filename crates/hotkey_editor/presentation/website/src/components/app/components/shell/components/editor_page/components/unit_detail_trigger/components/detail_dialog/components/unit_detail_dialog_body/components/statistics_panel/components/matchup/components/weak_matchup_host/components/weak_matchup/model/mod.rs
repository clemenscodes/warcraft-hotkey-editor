use super::super::super::super::super::subject::MatchupSubject;
use super::view::WeakMatchupView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct WeakMatchupModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
}

impl From<&WeakMatchupView> for WeakMatchupModel {
    fn from(view: &WeakMatchupView) -> Self {
        let WeakMatchupView {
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

impl Layer for WeakMatchupModel {
    type Layer = PresentationLayer;
}

impl Model for WeakMatchupModel {
    type View = WeakMatchupView;
}
