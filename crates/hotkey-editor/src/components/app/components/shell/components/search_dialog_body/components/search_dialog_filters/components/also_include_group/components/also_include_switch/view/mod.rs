use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct AlsoIncludeSwitchView {
    pub label: &'static str,
    pub popover_text: &'static str,
    pub is_on: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for AlsoIncludeSwitchView {
    type Layer = PresentationLayer;
}

impl View for AlsoIncludeSwitchView {}
