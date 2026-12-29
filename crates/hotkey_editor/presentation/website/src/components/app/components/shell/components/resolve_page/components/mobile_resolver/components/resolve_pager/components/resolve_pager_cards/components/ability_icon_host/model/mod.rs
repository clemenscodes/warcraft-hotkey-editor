use super::view::AbilityIconHostView;
use crate::services::carriers::InspectedAbility;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AbilityIconHostModel {
    pub name: String,
    pub icon_address: Option<String>,
    pub carrier_count: usize,
    pub winner_state: bool,
    pub lock_state: bool,
    pub inspection: InspectedAbility,
}

impl From<&AbilityIconHostView> for AbilityIconHostModel {
    fn from(view: &AbilityIconHostView) -> Self {
        let AbilityIconHostView {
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

impl Layer for AbilityIconHostModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityIconHostModel {
    type View = AbilityIconHostView;
}
