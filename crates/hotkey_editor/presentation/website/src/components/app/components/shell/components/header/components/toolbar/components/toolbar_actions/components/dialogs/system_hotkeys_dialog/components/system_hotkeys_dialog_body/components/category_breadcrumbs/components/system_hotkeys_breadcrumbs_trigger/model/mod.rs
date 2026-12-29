use super::view::SystemHotkeysBreadcrumbsTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerModel {
    pub label: String,
    pub open_state: bool,
    pub toggle_handler: EventHandler<MouseEvent>,
}

impl From<&SystemHotkeysBreadcrumbsTriggerView> for SystemHotkeysBreadcrumbsTriggerModel {
    fn from(view: &SystemHotkeysBreadcrumbsTriggerView) -> Self {
        let SystemHotkeysBreadcrumbsTriggerView {
            label,
            open_state,
            toggle_handler,
        } = view.clone();
        Self {
            label,
            open_state,
            toggle_handler,
        }
    }
}

impl Layer for SystemHotkeysBreadcrumbsTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysBreadcrumbsTriggerModel {
    type View = SystemHotkeysBreadcrumbsTriggerView;
}
