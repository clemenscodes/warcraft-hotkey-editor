use super::view::RaceTabsView;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_race::Race;

#[derive(Clone, Copy, PartialEq)]
pub struct RaceTabsModel {
    pub active_race: Race,
    pub select_handler: EventHandler<Race>,
}

impl From<&RaceTabsView> for RaceTabsModel {
    fn from(view: &RaceTabsView) -> Self {
        let RaceTabsView {
            active_race,
            select_handler,
        } = view.clone();
        Self {
            active_race,
            select_handler,
        }
    }
}

impl Layer for RaceTabsModel {
    type Layer = PresentationLayer;
}

impl Model for RaceTabsModel {
    type View = RaceTabsView;
}
