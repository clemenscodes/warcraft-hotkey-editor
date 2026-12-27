use super::view::AbilityIconView;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityIconModel {
    #[props(into)]
    pub name: String,
    pub icon_url: Option<String>,
    pub carrier_count: usize,
    pub is_winner: bool,
    pub lock_state: bool,
    pub inspection: InspectedAbility,
}

impl From<&AbilityIconView> for AbilityIconModel {
    fn from(view: &AbilityIconView) -> Self {
        let AbilityIconView {
            name,
            icon_url,
            carrier_count,
            is_winner,
            lock_state,
            inspection,
        } = view.clone();
        Self {
            name,
            icon_url,
            carrier_count,
            is_winner,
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
