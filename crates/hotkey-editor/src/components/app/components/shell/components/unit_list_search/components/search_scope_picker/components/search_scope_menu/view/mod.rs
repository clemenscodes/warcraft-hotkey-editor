use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SearchScopeMenuView {
    pub unit_label: String,
    pub ability_label: String,
    pub unit_is_active: bool,
    pub ability_is_active: bool,
    pub select_unit: EventHandler<MouseEvent>,
    pub select_ability: EventHandler<MouseEvent>,
}

impl Layer for SearchScopeMenuView {
    type Layer = PresentationLayer;
}

impl View for SearchScopeMenuView {}
