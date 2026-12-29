use super::view::RaceTabView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct RaceTabModel {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&RaceTabView> for RaceTabModel {
    fn from(view: &RaceTabView) -> Self {
        let RaceTabView {
            label,
            click_handler,
            key_press_handler,
        } = view.clone();
        Self {
            label,
            click_handler,
            key_press_handler,
        }
    }
}

impl Layer for RaceTabModel {
    type Layer = PresentationLayer;
}

impl Model for RaceTabModel {
    type View = RaceTabView;
}
