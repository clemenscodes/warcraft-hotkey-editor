use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SlotKeyLabelView {
    #[props(into)]
    pub label: String,
    pub conflict: bool,
}

impl Layer for SlotKeyLabelView {
    type Layer = PresentationLayer;
}

impl View for SlotKeyLabelView {}
