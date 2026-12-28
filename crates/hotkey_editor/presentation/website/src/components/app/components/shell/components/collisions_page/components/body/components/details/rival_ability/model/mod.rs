use super::view::RivalAbilityView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct RivalAbilityModel {
    pub ability_name: String,
    pub ability_identity: ObjectIdentity,
    pub icon_address: Option<String>,
    pub unit_identity: ObjectIdentity,
}

impl From<&RivalAbilityView> for RivalAbilityModel {
    fn from(view: &RivalAbilityView) -> Self {
        let RivalAbilityView {
            ability_name,
            ability_identity,
            icon_address,
            unit_identity,
        } = view.clone();
        Self {
            ability_name,
            ability_identity,
            icon_address,
            unit_identity,
        }
    }
}

impl Layer for RivalAbilityModel {
    type Layer = PresentationLayer;
}

impl Model for RivalAbilityModel {
    type View = RivalAbilityView;
}
