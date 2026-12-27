use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct RivalAbilityView {
    pub ability_name: String,
    pub ability_id: ObjectIdentity,
    pub icon_url: Option<String>,
    pub unit_id: ObjectIdentity,
}

impl Layer for RivalAbilityView {
    type Layer = PresentationLayer;
}

impl View for RivalAbilityView {}
