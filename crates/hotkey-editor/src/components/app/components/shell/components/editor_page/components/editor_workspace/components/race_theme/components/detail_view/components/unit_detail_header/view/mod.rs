use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UnitDetailHeaderView {
    pub unit_name: String,
    pub unit_id: ObjectIdentity,
    pub portrait_url: Option<String>,
    pub has_hero_attributes: bool,
}

impl Layer for UnitDetailHeaderView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailHeaderView {}
