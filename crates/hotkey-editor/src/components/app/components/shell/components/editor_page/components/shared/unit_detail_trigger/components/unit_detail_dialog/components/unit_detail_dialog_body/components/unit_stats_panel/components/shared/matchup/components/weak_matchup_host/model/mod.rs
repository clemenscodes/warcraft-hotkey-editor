use super::super::super::subject::MatchupSubject;
use super::view::WeakMatchupHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct WeakMatchupHostModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    #[props(into)]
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
