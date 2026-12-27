use super::super::super::super::super::subject::MatchupSubject;
use super::view::StrongMatchupView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StrongMatchupModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    #[props(into)]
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
