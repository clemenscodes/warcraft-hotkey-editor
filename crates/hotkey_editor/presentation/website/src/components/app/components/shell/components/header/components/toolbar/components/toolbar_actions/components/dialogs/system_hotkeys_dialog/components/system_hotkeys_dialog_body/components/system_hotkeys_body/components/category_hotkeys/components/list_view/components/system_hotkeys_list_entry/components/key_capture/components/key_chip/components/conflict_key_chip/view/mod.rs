use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictKeyChipView {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
}

impl Layer for ConflictKeyChipView {
    type Layer = PresentationLayer;
}

impl View for ConflictKeyChipView {}
