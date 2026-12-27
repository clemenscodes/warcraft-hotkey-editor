use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ConflictAbilityTriggerView {
    pub onclick: EventHandler<MouseEvent>,
    pub icon_src: Option<String>,
    pub icon_alt: String,
}

impl Layer for ConflictAbilityTriggerView {
    type Layer = PresentationLayer;
}

impl View for ConflictAbilityTriggerView {}
