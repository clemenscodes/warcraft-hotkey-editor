use super::view::SelectedUnitCardButtonView;
use crate::components::app::components::shell::components::icons::IconAddress;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct SelectedUnitCardButtonModel {
    pub icon_path: Option<IconAddress>,
    pub display_name: String,
    pub unit_identity: ObjectIdentity,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&SelectedUnitCardButtonView> for SelectedUnitCardButtonModel {
    fn from(view: &SelectedUnitCardButtonView) -> Self {
        let SelectedUnitCardButtonView {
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

impl Layer for SelectedUnitCardButtonModel {
    type Layer = PresentationLayer;
}

impl Model for SelectedUnitCardButtonModel {
    type View = SelectedUnitCardButtonView;
}
