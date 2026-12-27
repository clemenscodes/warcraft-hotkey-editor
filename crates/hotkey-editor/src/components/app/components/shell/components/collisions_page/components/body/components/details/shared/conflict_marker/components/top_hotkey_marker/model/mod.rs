use super::view::TopHotkeyMarkerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TopHotkeyMarkerModel {
    #[props(into)]
    pub label: String,
}

impl From<&TopHotkeyMarkerView> for TopHotkeyMarkerModel {
    fn from(view: &TopHotkeyMarkerView) -> Self {
        let TopHotkeyMarkerView { label } = view.clone();
        Self { label }
    }
}

impl Layer for TopHotkeyMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for TopHotkeyMarkerModel {
    type View = TopHotkeyMarkerView;
}
