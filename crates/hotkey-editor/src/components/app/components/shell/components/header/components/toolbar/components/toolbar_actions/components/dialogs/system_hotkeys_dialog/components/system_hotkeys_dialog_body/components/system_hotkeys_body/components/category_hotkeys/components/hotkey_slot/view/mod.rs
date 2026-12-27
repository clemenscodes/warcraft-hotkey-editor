use super::state::SystemSlotState;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HotkeySlotView {
    pub state: SystemSlotState,
    pub slot_label: String,
    pub key_label: String,
    pub conflict: bool,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPosition,
    pub drag_state: bool,
}

impl Layer for HotkeySlotView {
    type Layer = PresentationLayer;
}

impl View for HotkeySlotView {}
