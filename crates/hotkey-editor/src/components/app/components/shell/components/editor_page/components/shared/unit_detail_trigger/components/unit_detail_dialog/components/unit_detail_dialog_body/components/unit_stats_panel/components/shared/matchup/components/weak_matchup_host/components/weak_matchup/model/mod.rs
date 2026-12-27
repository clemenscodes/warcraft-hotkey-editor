use super::super::super::super::super::subject::MatchupSubject;
use super::view::WeakMatchupView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct WeakMatchupModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    #[props(into)]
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
