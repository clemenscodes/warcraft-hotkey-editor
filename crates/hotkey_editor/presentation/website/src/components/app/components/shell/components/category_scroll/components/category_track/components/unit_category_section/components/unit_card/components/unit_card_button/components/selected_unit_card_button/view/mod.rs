use crate::components::app::components::shell::components::icons::IconAddress;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct SelectedUnitCardButtonView {
    pub icon_path: Option<IconAddress>,
    #[props(into)]
    pub display_name: String,
    pub unit_identity: ObjectIdentity,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl Layer for SelectedUnitCardButtonView {
    type Layer = PresentationLayer;
}

impl View for SelectedUnitCardButtonView {}
