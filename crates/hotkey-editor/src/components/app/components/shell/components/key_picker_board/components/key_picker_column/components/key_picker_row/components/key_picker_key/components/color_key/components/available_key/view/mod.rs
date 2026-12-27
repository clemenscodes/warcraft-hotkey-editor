use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPlacement,
};
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct AvailableKeyView {
    pub label: String,
    pub lock_state: bool,
    pub onclick: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
    pub tooltip_anchor: TooltipAnchor,
}

impl Layer for AvailableKeyView {
    type Layer = PresentationLayer;
}

impl View for AvailableKeyView {}
