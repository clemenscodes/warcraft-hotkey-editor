use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct InlineHotkeyMarkerView {
    pub label: String,
}

impl Layer for InlineHotkeyMarkerView {
    type Layer = PresentationLayer;
}

impl View for InlineHotkeyMarkerView {}
