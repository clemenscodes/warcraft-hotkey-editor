use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct KeyChipView {
    pub conflict: bool,
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
}

impl Layer for KeyChipView {
    type Layer = PresentationLayer;
}

impl View for KeyChipView {}
