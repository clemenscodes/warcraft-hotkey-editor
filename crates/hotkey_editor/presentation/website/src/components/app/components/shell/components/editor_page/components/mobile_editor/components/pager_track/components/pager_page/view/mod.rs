use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct PagerPageView {
    pub unit_identities: Vec<ObjectIdentity>,
}

impl Layer for PagerPageView {
    type Layer = PresentationLayer;
}

impl View for PagerPageView {}
