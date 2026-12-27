use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerView {
    pub label: String,
    pub is_open: bool,
    pub on_toggle: EventHandler<MouseEvent>,
}

impl Layer for SystemHotkeysBreadcrumbsTriggerView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysBreadcrumbsTriggerView {}
