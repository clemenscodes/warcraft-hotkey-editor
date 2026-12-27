use super::state::SystemSlotState;
use super::view::SystemSlotView;
use crate::components::app::components::shell::components::tooltip::TooltipPlacement;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemSlotModel {
    pub state: SystemSlotState,
    #[props(into)]
    pub slot_label: String,
    #[props(into)]
    pub key_label: String,
    pub conflict: bool,
    #[props(into)]
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
    #[props(default = false)]
    pub drag_state: bool,
}

impl From<&SystemSlotView> for SystemSlotModel {
    fn from(view: &SystemSlotView) -> Self {
        let SystemSlotView {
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

impl Layer for SystemSlotModel {
    type Layer = PresentationLayer;
}

impl Model for SystemSlotModel {
    type View = SystemSlotView;
}
