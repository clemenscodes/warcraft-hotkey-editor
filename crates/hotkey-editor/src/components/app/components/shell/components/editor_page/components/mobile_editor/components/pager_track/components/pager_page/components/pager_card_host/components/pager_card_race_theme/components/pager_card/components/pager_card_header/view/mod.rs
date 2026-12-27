use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerCardHeaderView {
    pub icon_url: Option<String>,
    pub name: String,
    pub unit_id: ObjectIdentity,
}

impl Layer for PagerCardHeaderView {
    type Layer = PresentationLayer;
}

impl View for PagerCardHeaderView {}
