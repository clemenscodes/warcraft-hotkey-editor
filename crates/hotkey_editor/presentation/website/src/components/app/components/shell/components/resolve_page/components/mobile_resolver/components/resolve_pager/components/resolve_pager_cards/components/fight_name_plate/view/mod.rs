use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct FightNamePlateView {
    #[props(into)]
    pub name: String,
    pub object_identity: ObjectIdentity,
}

impl Layer for FightNamePlateView {
    type Layer = PresentationLayer;
}

impl View for FightNamePlateView {}
