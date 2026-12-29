use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HighlightedSlotView {
    pub slot_label: String,
    pub key_label: String,
    pub conflict: bool,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
    pub drag_state: bool,
}

impl Layer for HighlightedSlotView {
    type Layer = PresentationLayer;
}

impl View for HighlightedSlotView {}
