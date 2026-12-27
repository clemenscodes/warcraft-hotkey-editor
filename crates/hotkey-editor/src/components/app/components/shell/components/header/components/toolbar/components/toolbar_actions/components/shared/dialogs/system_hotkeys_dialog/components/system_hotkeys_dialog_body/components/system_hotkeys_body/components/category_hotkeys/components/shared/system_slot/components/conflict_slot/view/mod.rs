use crate::components::app::components::shell::components::shared::tooltip::TooltipPlacement;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ConflictSlotView {
    pub slot_label: String,
    pub key_label: String,
    pub conflict: bool,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
    pub dragging: bool,
}

impl Layer for ConflictSlotView {
    type Layer = PresentationLayer;
}

impl View for ConflictSlotView {}
