use super::state::SystemSlotState;
use super::view::HotkeySlotView;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeySlotModel {
    pub state: SystemSlotState,
    #[props(into)]
    pub slot_label: String,
    #[props(into)]
    pub key_label: String,
    pub conflict: bool,
    #[props(into)]
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPosition,
    #[props(default = false)]
    pub drag_state: bool,
}

impl From<&HotkeySlotView> for HotkeySlotModel {
    fn from(view: &HotkeySlotView) -> Self {
        let HotkeySlotView {
            state,
            slot_label,
            key_label,
            conflict,
            tooltip_text,
            tooltip_placement,
            drag_state,
        } = view.clone();
        Self {
            state,
            slot_label,
            key_label,
            conflict,
            tooltip_text,
            tooltip_placement,
            drag_state,
        }
    }
}

impl Layer for HotkeySlotModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeySlotModel {
    type View = HotkeySlotView;
}
