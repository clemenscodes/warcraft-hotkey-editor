use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerCaretView {
    pub open_state: bool,
}

impl Layer for SystemHotkeysBreadcrumbsTriggerCaretView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysBreadcrumbsTriggerCaretView {}
