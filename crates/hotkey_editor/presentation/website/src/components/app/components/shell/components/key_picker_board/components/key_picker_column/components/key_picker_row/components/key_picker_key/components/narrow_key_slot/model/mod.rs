use super::view::NarrowKeySlotView;
use crate::components::app::components::shell::components::key_picker_board::components::key_picker_column::components::key_picker_row::components::key_picker_key::components::color_key::ColorKeyState;
use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPosition,
};
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct NarrowKeySlotModel {
    pub state: ColorKeyState,
    pub label: String,
    pub lock_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
    pub tooltip_anchor: TooltipAnchor,
}

impl From<&NarrowKeySlotView> for NarrowKeySlotModel {
    fn from(view: &NarrowKeySlotView) -> Self {
        let NarrowKeySlotView {
            state,
            label,
            lock_state,
            click_handler,
            tooltip_text,
            tooltip_position,
            tooltip_anchor,
        } = view.clone();
        Self {
            state,
            label,
            lock_state,
            click_handler,
            tooltip_text,
            tooltip_position,
            tooltip_anchor,
        }
    }
}

impl Layer for NarrowKeySlotModel {
    type Layer = PresentationLayer;
}

impl Model for NarrowKeySlotModel {
    type View = NarrowKeySlotView;
}
