use super::super::super::subject::MatchupSubject;
use super::view::WeakMatchupHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct WeakMatchupHostModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
}

impl From<&WeakMatchupHostView> for WeakMatchupHostModel {
    fn from(view: &WeakMatchupHostView) -> Self {
        let WeakMatchupHostView {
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

impl Layer for WeakMatchupHostModel {
    type Layer = PresentationLayer;
}

impl Model for WeakMatchupHostModel {
    type View = WeakMatchupHostView;
}
