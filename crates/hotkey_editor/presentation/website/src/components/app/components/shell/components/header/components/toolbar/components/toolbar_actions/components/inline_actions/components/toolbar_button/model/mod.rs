use super::view::ToolbarButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq, Default)]
pub struct ToolbarButtonModel {
    pub icon: &'static str,
    pub accessible_label: &'static str,
    pub lock_state: bool,
    pub popup_kind: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&ToolbarButtonView> for ToolbarButtonModel {
    fn from(view: &ToolbarButtonView) -> Self {
        let ToolbarButtonView {
            icon,
            accessible_label,
            lock_state,
            popup_kind,
            expansion_state,
            press_state,
            click_handler,
        } = view.clone();
        Self {
            icon,
            accessible_label,
            lock_state,
            popup_kind,
            expansion_state,
            press_state,
            click_handler,
        }
    }
}

impl Layer for ToolbarButtonModel {
    type Layer = PresentationLayer;
}

impl Model for ToolbarButtonModel {
    type View = ToolbarButtonView;
}
