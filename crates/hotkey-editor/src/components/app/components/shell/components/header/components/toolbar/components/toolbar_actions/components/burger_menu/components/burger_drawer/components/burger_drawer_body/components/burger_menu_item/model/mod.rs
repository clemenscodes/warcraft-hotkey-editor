use super::state::BurgerItemState;
use super::view::BurgerMenuItemView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerMenuItemModel {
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

impl From<&BurgerMenuItemView> for BurgerMenuItemModel {
    fn from(view: &BurgerMenuItemView) -> Self {
        let BurgerMenuItemView {
            icon,
            label,
            state,
            lock_state,
            role,
            aria_haspopup,
            expansion_state,
            press_state,
            aria_label,
            onclick,
        } = view.clone();
        Self {
            icon,
            label,
            state,
            lock_state,
            role,
            aria_haspopup,
            expansion_state,
            press_state,
            aria_label,
            onclick,
        }
    }
}

impl Layer for BurgerMenuItemModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerMenuItemModel {
    type View = BurgerMenuItemView;
}
