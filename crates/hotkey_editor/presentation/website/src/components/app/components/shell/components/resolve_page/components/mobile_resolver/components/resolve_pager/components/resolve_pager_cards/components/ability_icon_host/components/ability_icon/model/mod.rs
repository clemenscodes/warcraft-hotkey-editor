use super::view::AbilityIconView;
use crate::services::carriers::InspectedAbility;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AbilityIconModel {
    pub name: String,
    pub icon_address: Option<String>,
    pub carrier_count: usize,
    pub winner_state: bool,
    pub lock_state: bool,
    pub inspection: InspectedAbility,
}

impl From<&AbilityIconView> for AbilityIconModel {
    fn from(view: &AbilityIconView) -> Self {
        let AbilityIconView {
            name,
            icon_address,
            carrier_count,
            winner_state,
            lock_state,
            inspection,
        } = view.clone();
        Self {
            name,
            icon_address,
            carrier_count,
            winner_state,
            lock_state,
            inspection,
        }
    }
}

impl Layer for AbilityIconModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityIconModel {
    type View = AbilityIconView;
}
