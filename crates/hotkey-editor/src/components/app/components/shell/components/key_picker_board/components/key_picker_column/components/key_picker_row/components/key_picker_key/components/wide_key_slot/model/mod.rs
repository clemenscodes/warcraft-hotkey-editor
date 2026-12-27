use super::view::WideKeySlotView;
use crate::components::app::components::shell::components::key_picker_board::components::key_picker_column::components::key_picker_row::components::key_picker_key::components::color_key::ColorKeyState;
use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPlacement,
};
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct WideKeySlotModel {
    pub state: ColorKeyState,
    pub label: String,
    pub lock_state: bool,
    pub onclick: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
    pub tooltip_anchor: TooltipAnchor,
}

impl From<&WideKeySlotView> for WideKeySlotModel {
    fn from(view: &WideKeySlotView) -> Self {
        let WideKeySlotView {
            state,
            label,
            lock_state,
            onclick,
            tooltip_text,
            tooltip_placement,
            tooltip_anchor,
        } = view.clone();
        Self {
            state,
            label,
            lock_state,
            onclick,
            tooltip_text,
            tooltip_placement,
            tooltip_anchor,
        }
    }
}

impl Layer for WideKeySlotModel {
    type Layer = PresentationLayer;
}

impl Model for WideKeySlotModel {
    type View = WideKeySlotView;
}
