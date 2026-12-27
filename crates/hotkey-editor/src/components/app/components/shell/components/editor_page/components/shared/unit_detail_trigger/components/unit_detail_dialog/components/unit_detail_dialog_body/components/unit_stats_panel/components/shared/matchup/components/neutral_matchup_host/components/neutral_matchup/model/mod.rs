use super::super::super::super::super::subject::MatchupSubject;
use super::view::NeutralMatchupView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct NeutralMatchupModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    #[props(into)]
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
