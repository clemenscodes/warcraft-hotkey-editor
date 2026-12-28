use crate::components::app::components::shell::components::icons::IconAddress;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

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
