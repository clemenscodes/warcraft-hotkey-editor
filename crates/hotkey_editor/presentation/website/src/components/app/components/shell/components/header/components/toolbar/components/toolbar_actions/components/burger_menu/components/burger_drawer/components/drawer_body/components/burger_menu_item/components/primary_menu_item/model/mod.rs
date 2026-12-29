use super::view::PrimaryMenuItemView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PrimaryMenuItemModel {
    pub icon: &'static str,
    pub label: String,
    pub lock_state: bool,
    pub role: Option<&'static str>,
    pub popup_kind: Option<&'static str>,
    pub expansion_state: Option<&'static str>,
    pub press_state: Option<&'static str>,
    pub accessible_label: Option<&'static str>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&PrimaryMenuItemView> for PrimaryMenuItemModel {
    fn from(view: &PrimaryMenuItemView) -> Self {
        let PrimaryMenuItemView {
            icon,
            label,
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

impl Layer for PrimaryMenuItemModel {
    type Layer = PresentationLayer;
}

impl Model for PrimaryMenuItemModel {
    type View = PrimaryMenuItemView;
}
