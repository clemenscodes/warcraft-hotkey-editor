use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_race::Race;

#[derive(Clone, PartialEq)]
pub struct RaceScopeBadgeView {
    pub race: Race,
    pub is_active: bool,
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl Layer for RaceScopeBadgeView {
    type Layer = PresentationLayer;
}

impl View for RaceScopeBadgeView {}
