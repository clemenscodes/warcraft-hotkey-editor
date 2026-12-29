use super::state::BurgerItemState;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerMenuItemView {
    pub icon: &'static str,
    pub label: String,
    pub state: BurgerItemState,
    pub lock_state: bool,
    pub role: Option<&'static str>,
    pub popup_kind: Option<&'static str>,
    pub expansion_state: Option<&'static str>,
    pub press_state: Option<&'static str>,
    pub accessible_label: Option<&'static str>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for BurgerMenuItemView {
    type Layer = PresentationLayer;
}

impl View for BurgerMenuItemView {}
