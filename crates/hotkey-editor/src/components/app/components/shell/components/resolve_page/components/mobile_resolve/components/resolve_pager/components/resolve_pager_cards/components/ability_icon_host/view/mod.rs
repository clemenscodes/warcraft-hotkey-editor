use crate::services::carriers::InspectedAbility;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct AbilityIconHostView {
    pub name: String,
    pub icon_url: Option<String>,
    pub carrier_count: usize,
    pub is_winner: bool,
    pub lock_state: bool,
    pub inspection: InspectedAbility,
}

impl Layer for AbilityIconHostView {
    type Layer = PresentationLayer;
}

impl View for AbilityIconHostView {}
