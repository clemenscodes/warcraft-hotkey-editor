use super::state::SystemSlotState;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeySlotView {
    pub state: SystemSlotState,
    #[props(into)]
    pub slot_label: String,
    #[props(into)]
    pub key_label: String,
    pub conflict: bool,
    #[props(into)]
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
    #[props(default = false)]
    pub drag_state: bool,
}

impl Layer for HotkeySlotView {
    type Layer = PresentationLayer;
}

impl View for HotkeySlotView {}
