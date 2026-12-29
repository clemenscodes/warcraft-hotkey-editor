use super::state::BurgerItemState;
use super::view::BurgerMenuItemView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct BurgerMenuItemModel {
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

impl From<&BurgerMenuItemView> for BurgerMenuItemModel {
    fn from(view: &BurgerMenuItemView) -> Self {
        let BurgerMenuItemView {
            icon,
            label,
            state,
            lock_state,
            role,
            popup_kind,
            expansion_state,
            press_state,
            accessible_label,
            click_handler,
        } = view.clone();
        Self {
            icon,
            label,
            state,
            lock_state,
            role,
            popup_kind,
            expansion_state,
            press_state,
            accessible_label,
            click_handler,
        }
    }
}

impl Layer for BurgerMenuItemModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerMenuItemModel {
    type View = BurgerMenuItemView;
}
