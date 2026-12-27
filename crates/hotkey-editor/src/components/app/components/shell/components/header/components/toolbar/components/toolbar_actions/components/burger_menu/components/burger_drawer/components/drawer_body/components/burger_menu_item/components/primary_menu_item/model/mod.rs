use super::view::PrimaryMenuItemView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PrimaryMenuItemModel {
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

impl From<&PrimaryMenuItemView> for PrimaryMenuItemModel {
    fn from(view: &PrimaryMenuItemView) -> Self {
        let PrimaryMenuItemView {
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

impl Layer for PrimaryMenuItemModel {
    type Layer = PresentationLayer;
}

impl Model for PrimaryMenuItemModel {
    type View = PrimaryMenuItemView;
}
