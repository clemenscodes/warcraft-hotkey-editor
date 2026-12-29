use super::view::RaceScopeBadgeView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::race::Race;

#[derive(Clone, PartialEq)]
pub struct RaceScopeBadgeModel {
    pub race: Race,
    pub activity: bool,
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&RaceScopeBadgeView> for RaceScopeBadgeModel {
    fn from(view: &RaceScopeBadgeView) -> Self {
        let RaceScopeBadgeView {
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

impl Layer for RaceScopeBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for RaceScopeBadgeModel {
    type View = RaceScopeBadgeView;
}
