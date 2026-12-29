use super::view::IdleMenuItemView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct IdleMenuItemModel {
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

impl From<&IdleMenuItemView> for IdleMenuItemModel {
    fn from(view: &IdleMenuItemView) -> Self {
        let IdleMenuItemView {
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

impl Layer for IdleMenuItemModel {
    type Layer = PresentationLayer;
}

impl Model for IdleMenuItemModel {
    type View = IdleMenuItemView;
}
