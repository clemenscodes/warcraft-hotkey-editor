use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictUnitView {
    pub unit_identity: ObjectIdentity,
    pub icon_address: Option<String>,
    #[props(into)]
    pub name: String,
}

impl Layer for IslandConflictUnitView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictUnitView {}
