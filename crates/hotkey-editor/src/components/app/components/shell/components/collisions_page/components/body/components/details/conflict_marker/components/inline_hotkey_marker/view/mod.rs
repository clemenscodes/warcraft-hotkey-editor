use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct InlineHotkeyMarkerView {
    pub label: String,
}

impl Layer for InlineHotkeyMarkerView {
    type Layer = PresentationLayer;
}

impl View for InlineHotkeyMarkerView {}
