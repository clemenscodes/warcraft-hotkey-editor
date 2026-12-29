use crate::components::app::components::shell::components::icons::IconAddress;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::unit::UnitKind;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCardView {
    pub unit_identity: ObjectIdentity,
    pub display_name: String,
    pub icon_path: Option<IconAddress>,
    pub unit_kind: UnitKind,
}

impl Layer for UnitCardView {
    type Layer = PresentationLayer;
}

impl View for UnitCardView {}
