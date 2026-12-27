use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HeroLevelTriggerView {
    pub text: String,
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for HeroLevelTriggerView {
    type Layer = PresentationLayer;
}

impl View for HeroLevelTriggerView {}
