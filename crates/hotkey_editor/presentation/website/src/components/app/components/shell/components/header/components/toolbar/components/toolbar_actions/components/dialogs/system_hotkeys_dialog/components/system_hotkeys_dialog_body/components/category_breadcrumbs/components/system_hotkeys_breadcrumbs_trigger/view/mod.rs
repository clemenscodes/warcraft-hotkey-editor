use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerView {
    #[props(into)]
    pub label: String,
    pub open_state: bool,
    pub toggle_handler: EventHandler<MouseEvent>,
}

impl Layer for SystemHotkeysBreadcrumbsTriggerView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysBreadcrumbsTriggerView {}
