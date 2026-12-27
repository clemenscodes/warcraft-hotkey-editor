use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ToggleButtonView {
    pub label: &'static str,
    pub active: bool,
    pub title: Option<&'static str>,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl Layer for ToggleButtonView {
    type Layer = PresentationLayer;
}

impl View for ToggleButtonView {}
