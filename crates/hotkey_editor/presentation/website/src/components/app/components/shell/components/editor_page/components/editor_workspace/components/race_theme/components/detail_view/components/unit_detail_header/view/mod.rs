use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailHeaderView {
    pub unit_name: String,
    pub unit_identity: ObjectIdentity,
    pub portrait_address: Option<String>,
    pub has_hero_attributes: bool,
}

impl Layer for UnitDetailHeaderView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailHeaderView {}
