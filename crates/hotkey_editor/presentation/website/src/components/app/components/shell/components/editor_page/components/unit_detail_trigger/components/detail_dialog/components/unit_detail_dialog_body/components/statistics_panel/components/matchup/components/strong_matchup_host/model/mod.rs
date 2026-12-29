use super::super::super::subject::MatchupSubject;
use super::view::StrongMatchupHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct StrongMatchupHostModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    pub title: String,
}

impl From<&StrongMatchupHostView> for StrongMatchupHostModel {
    fn from(view: &StrongMatchupHostView) -> Self {
        let StrongMatchupHostView {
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

impl Layer for StrongMatchupHostModel {
    type Layer = PresentationLayer;
}

impl Model for StrongMatchupHostModel {
    type View = StrongMatchupHostView;
}
