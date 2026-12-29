use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct InlineHotkeyMarkerView {
    #[props(into)]
    pub label: String,
}

impl Layer for InlineHotkeyMarkerView {
    type Layer = PresentationLayer;
}

impl View for InlineHotkeyMarkerView {}
