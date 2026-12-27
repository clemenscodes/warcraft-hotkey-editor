use super::view::InlineHotkeyMarkerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InlineHotkeyMarkerModel {
    #[props(into)]
    pub label: String,
}

impl From<&InlineHotkeyMarkerView> for InlineHotkeyMarkerModel {
    fn from(view: &InlineHotkeyMarkerView) -> Self {
        let InlineHotkeyMarkerView { label } = view.clone();
        Self { label }
    }
}

impl Layer for InlineHotkeyMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for InlineHotkeyMarkerModel {
    type View = InlineHotkeyMarkerView;
}
