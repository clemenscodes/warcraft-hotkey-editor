use crate::services::carriers::InspectedAbility;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityIconHostView {
    #[props(into)]
    pub name: String,
    pub icon_address: Option<String>,
    pub carrier_count: usize,
    pub winner_state: bool,
    pub lock_state: bool,
    pub inspection: InspectedAbility,
}

impl Layer for AbilityIconHostView {
    type Layer = PresentationLayer;
}

impl View for AbilityIconHostView {}
