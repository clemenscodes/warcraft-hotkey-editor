use super::view::RivalAbilityView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct RivalAbilityModel {
    #[props(into)]
    pub ability_name: String,
    pub ability_id: ObjectIdentity,
    pub icon_url: Option<String>,
    pub unit_id: ObjectIdentity,
}

impl From<&RivalAbilityView> for RivalAbilityModel {
    fn from(view: &RivalAbilityView) -> Self {
        let RivalAbilityView {
            ability_name,
            ability_id,
            icon_url,
            unit_id,
        } = view.clone();
        Self {
            ability_name,
            ability_id,
            icon_url,
            unit_id,
        }
    }
}

impl Layer for RivalAbilityModel {
    type Layer = PresentationLayer;
}

impl Model for RivalAbilityModel {
    type View = RivalAbilityView;
}
