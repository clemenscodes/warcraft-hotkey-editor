use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::race::Race;

#[derive(Props, Clone, PartialEq)]
pub struct RaceTabsView {
    pub active_race: Race,
    pub select_handler: EventHandler<Race>,
}

impl Layer for RaceTabsView {
    type Layer = PresentationLayer;
}

impl View for RaceTabsView {}
