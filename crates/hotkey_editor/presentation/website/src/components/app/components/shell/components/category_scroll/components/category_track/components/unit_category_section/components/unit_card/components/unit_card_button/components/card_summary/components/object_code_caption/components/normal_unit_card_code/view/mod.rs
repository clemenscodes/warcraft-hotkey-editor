use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct NormalUnitCardIdentityView {
    pub unit_identity: ObjectIdentity,
}

impl Layer for NormalUnitCardIdentityView {
    type Layer = PresentationLayer;
}

impl View for NormalUnitCardIdentityView {}
