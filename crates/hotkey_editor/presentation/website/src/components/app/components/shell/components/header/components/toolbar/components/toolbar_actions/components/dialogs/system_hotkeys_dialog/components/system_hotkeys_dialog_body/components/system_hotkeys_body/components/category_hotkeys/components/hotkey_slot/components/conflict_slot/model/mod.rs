use super::view::ConflictSlotView;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ConflictSlotModel {
    pub slot_label: String,
    pub key_label: String,
    pub conflict: bool,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
    pub drag_state: bool,
}

impl From<&ConflictSlotView> for ConflictSlotModel {
    fn from(view: &ConflictSlotView) -> Self {
        let ConflictSlotView {
            slot_label,
            key_label,
            conflict,
            tooltip_text,
            tooltip_position,
            drag_state,
        } = view.clone();
        Self {
            slot_label,
            key_label,
            conflict,
            tooltip_text,
            tooltip_position,
            drag_state,
        }
    }
}

impl Layer for ConflictSlotModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictSlotModel {
    type View = ConflictSlotView;
}
