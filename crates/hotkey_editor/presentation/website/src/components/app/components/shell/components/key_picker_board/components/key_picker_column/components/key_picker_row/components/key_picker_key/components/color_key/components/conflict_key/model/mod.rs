use super::view::ConflictKeyView;
use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPosition,
};
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ConflictKeyModel {
    pub label: String,
    pub lock_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
    pub tooltip_anchor: TooltipAnchor,
}

impl From<&ConflictKeyView> for ConflictKeyModel {
    fn from(view: &ConflictKeyView) -> Self {
        let ConflictKeyView {
            label,
            lock_state,
            click_handler,
            tooltip_text,
            tooltip_position,
            tooltip_anchor,
        } = view.clone();
        Self {
            label,
            lock_state,
            click_handler,
            tooltip_text,
            tooltip_position,
            tooltip_anchor,
        }
    }
}

impl Layer for ConflictKeyModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictKeyModel {
    type View = ConflictKeyView;
}
