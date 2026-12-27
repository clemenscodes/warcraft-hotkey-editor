use super::super::super::subject::MatchupSubject;
use super::view::StrongMatchupHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StrongMatchupHostModel {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    #[props(into)]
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
