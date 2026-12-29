use super::super::super::super::super::subject::MatchupSubject;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct NeutralMatchupView {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    #[props(into)]
    pub title: String,
}

impl Layer for NeutralMatchupView {
    type Layer = PresentationLayer;
}

impl View for NeutralMatchupView {}
