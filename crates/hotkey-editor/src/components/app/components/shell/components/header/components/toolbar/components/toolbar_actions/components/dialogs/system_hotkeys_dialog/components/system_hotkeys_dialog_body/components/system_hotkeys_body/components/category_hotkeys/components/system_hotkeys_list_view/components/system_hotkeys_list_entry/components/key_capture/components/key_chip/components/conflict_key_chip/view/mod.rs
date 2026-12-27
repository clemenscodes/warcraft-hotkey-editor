use crate::components::app::components::shell::components::tooltip::TooltipPlacement;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ConflictKeyChipView {
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
}

impl Layer for ConflictKeyChipView {
    type Layer = PresentationLayer;
}

impl View for ConflictKeyChipView {}
