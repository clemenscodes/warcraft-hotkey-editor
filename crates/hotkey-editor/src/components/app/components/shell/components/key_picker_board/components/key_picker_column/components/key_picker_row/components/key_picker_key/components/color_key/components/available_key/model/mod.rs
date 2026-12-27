use super::view::AvailableKeyView;
use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPlacement,
};
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AvailableKeyModel {
    pub label: String,
    pub lock_state: bool,
    pub onclick: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
    pub tooltip_anchor: TooltipAnchor,
}

impl From<&AvailableKeyView> for AvailableKeyModel {
    fn from(view: &AvailableKeyView) -> Self {
        let AvailableKeyView {
            label,
            lock_state,
            onclick,
            tooltip_text,
            tooltip_placement,
            tooltip_anchor,
        } = view.clone();
        Self {
            label,
            lock_state,
            onclick,
            tooltip_text,
            tooltip_placement,
            tooltip_anchor,
        }
    }
}

impl Layer for AvailableKeyModel {
    type Layer = PresentationLayer;
}

impl Model for AvailableKeyModel {
    type View = AvailableKeyView;
}
