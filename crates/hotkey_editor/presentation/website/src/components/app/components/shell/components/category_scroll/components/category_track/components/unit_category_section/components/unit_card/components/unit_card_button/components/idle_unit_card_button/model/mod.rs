use super::view::IdleUnitCardButtonView;
use crate::components::app::components::shell::components::icons::IconAddress;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct IdleUnitCardButtonModel {
    pub icon_path: Option<IconAddress>,
    pub display_name: String,
    pub unit_identity: ObjectIdentity,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&IdleUnitCardButtonView> for IdleUnitCardButtonModel {
    fn from(view: &IdleUnitCardButtonView) -> Self {
        let IdleUnitCardButtonView {
            icon_path,
            display_name,
            unit_identity,
            click_handler,
            key_press_handler,
        } = view.clone();
        Self {
            icon_path,
            display_name,
            unit_identity,
            click_handler,
            key_press_handler,
        }
    }
}

impl Layer for IdleUnitCardButtonModel {
    type Layer = PresentationLayer;
}

impl Model for IdleUnitCardButtonModel {
    type View = IdleUnitCardButtonView;
}
