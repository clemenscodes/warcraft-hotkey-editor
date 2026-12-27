use super::super::super::subject::MatchupSubject;
use super::view::NeutralMatchupHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct NeutralMatchupHostModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    #[props(into)]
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
