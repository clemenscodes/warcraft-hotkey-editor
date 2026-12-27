use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::Race;

#[derive(Clone, PartialEq)]
pub struct RaceTabsView {
    pub active_race: Race,
    pub on_select: EventHandler<Race>,
}

impl Layer for RaceTabsView {
    type Layer = PresentationLayer;
}

impl View for RaceTabsView {}
