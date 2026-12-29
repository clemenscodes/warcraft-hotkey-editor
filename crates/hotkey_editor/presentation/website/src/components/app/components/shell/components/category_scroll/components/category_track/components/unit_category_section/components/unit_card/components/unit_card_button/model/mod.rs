use super::view::UnitCardButtonView;
use crate::components::app::components::shell::components::icons::IconAddress;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UnitCardButtonModel {
    pub icon_path: Option<IconAddress>,
    pub display_name: String,
    pub unit_identity: ObjectIdentity,
    pub selection_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&UnitCardButtonView> for UnitCardButtonModel {
    fn from(view: &UnitCardButtonView) -> Self {
        let UnitCardButtonView {
            icon_path,
            display_name,
            unit_identity,
            selection_state,
            click_handler,
            key_press_handler,
        } = view.clone();
        Self {
            icon_path,
            display_name,
            unit_identity,
            selection_state,
            click_handler,
            key_press_handler,
        }
    }
}

impl Layer for UnitCardButtonModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCardButtonModel {
    type View = UnitCardButtonView;
}
