use super::state::SystemSlotState;
use super::view::HotkeySlotView;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HotkeySlotModel {
    pub state: SystemSlotState,
    pub slot_label: String,
    pub key_label: String,
    pub conflict: bool,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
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
            tooltip_position,
            drag_state,
        } = view.clone();
        Self {
            state,
            slot_label,
            key_label,
            conflict,
            tooltip_text,
            tooltip_position,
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
