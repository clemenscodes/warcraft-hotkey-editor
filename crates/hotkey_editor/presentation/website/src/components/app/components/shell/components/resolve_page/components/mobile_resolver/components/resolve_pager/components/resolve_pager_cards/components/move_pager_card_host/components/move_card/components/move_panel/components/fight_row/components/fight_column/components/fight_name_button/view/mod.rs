use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct FightNameButtonView {
    #[props(into)]
    pub name: String,
    pub object_identity: ObjectIdentity,
    pub has_unit: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for FightNameButtonView {
    type Layer = PresentationLayer;
}

impl View for FightNameButtonView {}
