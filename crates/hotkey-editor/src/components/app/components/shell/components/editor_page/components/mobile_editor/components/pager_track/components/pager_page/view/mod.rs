use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerPageView {
    pub unit_ids: Vec<ObjectIdentity>,
}

impl Layer for PagerPageView {
    type Layer = PresentationLayer;
}

impl View for PagerPageView {}
