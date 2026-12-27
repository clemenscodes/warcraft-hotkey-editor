use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerCaretView {
    pub is_open: bool,
}

impl Layer for SystemHotkeysBreadcrumbsTriggerCaretView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysBreadcrumbsTriggerCaretView {}
