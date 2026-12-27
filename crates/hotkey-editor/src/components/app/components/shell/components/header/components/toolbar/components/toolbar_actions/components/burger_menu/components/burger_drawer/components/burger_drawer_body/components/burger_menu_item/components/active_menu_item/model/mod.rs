use super::view::ActiveMenuItemView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveMenuItemModel {
    pub icon: &'static str,
    pub label: String,
    pub lock_state: bool,
    pub role: Option<&'static str>,
    pub aria_haspopup: Option<&'static str>,
    pub expansion_state: Option<&'static str>,
    pub press_state: Option<&'static str>,
    pub aria_label: Option<&'static str>,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ActiveMenuItemView> for ActiveMenuItemModel {
    fn from(view: &ActiveMenuItemView) -> Self {
        let ActiveMenuItemView {
            icon,
            label,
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

impl Layer for ActiveMenuItemModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveMenuItemModel {
    type View = ActiveMenuItemView;
}
