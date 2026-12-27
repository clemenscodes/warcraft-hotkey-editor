use super::state::BurgerItemState;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BurgerMenuItemView {
    pub icon: &'static str,
    pub label: String,
    pub state: BurgerItemState,
    pub lock_state: bool,
    pub role: Option<&'static str>,
    pub aria_haspopup: Option<&'static str>,
    pub expansion_state: Option<&'static str>,
    pub press_state: Option<&'static str>,
    pub aria_label: Option<&'static str>,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for BurgerMenuItemView {
    type Layer = PresentationLayer;
}

impl View for BurgerMenuItemView {}
