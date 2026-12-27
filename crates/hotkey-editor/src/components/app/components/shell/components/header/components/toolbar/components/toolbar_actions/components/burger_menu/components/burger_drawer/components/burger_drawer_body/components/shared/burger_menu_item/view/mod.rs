use super::state::BurgerItemState;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BurgerMenuItemView {
    pub icon: &'static str,
    pub label: String,
    pub state: BurgerItemState,
    pub disabled: bool,
    pub role: Option<&'static str>,
    pub aria_haspopup: Option<&'static str>,
    pub aria_expanded: Option<&'static str>,
    pub aria_pressed: Option<&'static str>,
    pub aria_label: Option<&'static str>,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for BurgerMenuItemView {
    type Layer = PresentationLayer;
}

impl View for BurgerMenuItemView {}
