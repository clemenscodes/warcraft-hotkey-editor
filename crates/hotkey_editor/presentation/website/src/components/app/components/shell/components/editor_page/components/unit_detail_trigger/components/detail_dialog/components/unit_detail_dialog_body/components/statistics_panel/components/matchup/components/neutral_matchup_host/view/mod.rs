use super::super::super::subject::MatchupSubject;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct NeutralMatchupHostView {
    pub subject: MatchupSubject,
    pub multiplier: f32,
    #[props(into)]
    pub title: String,
}

impl Layer for NeutralMatchupHostView {
    type Layer = PresentationLayer;
}

impl View for NeutralMatchupHostView {}
