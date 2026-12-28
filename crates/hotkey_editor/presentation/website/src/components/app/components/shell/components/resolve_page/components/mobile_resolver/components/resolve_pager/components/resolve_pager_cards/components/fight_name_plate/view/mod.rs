use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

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
