use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_race::Race;

#[derive(Props, Clone, PartialEq)]
pub struct RaceTabsView {
    pub active_race: Race,
    pub select_handler: EventHandler<Race>,
}

impl Layer for RaceTabsView {
    type Layer = PresentationLayer;
}

impl View for RaceTabsView {}
