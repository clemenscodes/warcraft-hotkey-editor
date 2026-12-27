use super::view::SystemHotkeysBreadcrumbsTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerModel {
    #[props(into)]
    pub label: String,
    pub is_open: bool,
    pub on_toggle: EventHandler<MouseEvent>,
}

impl From<&SystemHotkeysBreadcrumbsTriggerView> for SystemHotkeysBreadcrumbsTriggerModel {
    fn from(view: &SystemHotkeysBreadcrumbsTriggerView) -> Self {
        let SystemHotkeysBreadcrumbsTriggerView {
            label,
            is_open,
            on_toggle,
        } = view.clone();
        Self {
            label,
            is_open,
            on_toggle,
        }
    }
}

impl Layer for SystemHotkeysBreadcrumbsTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysBreadcrumbsTriggerModel {
    type View = SystemHotkeysBreadcrumbsTriggerView;
}
