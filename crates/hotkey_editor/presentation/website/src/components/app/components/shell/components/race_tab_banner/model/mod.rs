use super::view::RaceTabBannerView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::race::Race;

#[derive(Clone, PartialEq)]
pub struct RaceTabBannerModel {
    pub race: Race,
    pub activity: bool,
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&RaceTabBannerView> for RaceTabBannerModel {
    fn from(view: &RaceTabBannerView) -> Self {
        let RaceTabBannerView {
            race,
            activity,
            label,
            click_handler,
            key_press_handler,
        } = view.clone();
        Self {
            race,
            activity,
            label,
            click_handler,
            key_press_handler,
        }
    }
}

impl Layer for RaceTabBannerModel {
    type Layer = PresentationLayer;
}

impl Model for RaceTabBannerModel {
    type View = RaceTabBannerView;
}
