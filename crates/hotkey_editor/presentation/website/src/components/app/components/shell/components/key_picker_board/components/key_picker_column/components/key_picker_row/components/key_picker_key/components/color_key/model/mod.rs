use super::state::ColorKeyState;
use super::view::ColorKeyView;
use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPosition,
};
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ColorKeyModel {
    pub state: ColorKeyState,
    pub label: String,
    pub lock_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
    pub tooltip_anchor: TooltipAnchor,
}

impl From<&ColorKeyView> for ColorKeyModel {
    fn from(view: &ColorKeyView) -> Self {
        let ColorKeyView {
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

impl Layer for ColorKeyModel {
    type Layer = PresentationLayer;
}

impl Model for ColorKeyModel {
    type View = ColorKeyView;
}
