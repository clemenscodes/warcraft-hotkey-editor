use super::view::IdleSlotView;
use crate::components::app::components::shell::components::tooltip::TooltipPlacement;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IdleSlotModel {
    pub slot_label: String,
    pub key_label: String,
    pub conflict: bool,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
    pub drag_state: bool,
}

impl From<&IdleSlotView> for IdleSlotModel {
    fn from(view: &IdleSlotView) -> Self {
        let IdleSlotView {
            slot_label,
            key_label,
            conflict,
            tooltip_text,
            tooltip_placement,
            drag_state,
        } = view.clone();
        Self {
            slot_label,
            key_label,
            conflict,
            tooltip_text,
            tooltip_placement,
            drag_state,
        }
    }
}

impl Layer for IdleSlotModel {
    type Layer = PresentationLayer;
}

impl Model for IdleSlotModel {
    type View = IdleSlotView;
}
