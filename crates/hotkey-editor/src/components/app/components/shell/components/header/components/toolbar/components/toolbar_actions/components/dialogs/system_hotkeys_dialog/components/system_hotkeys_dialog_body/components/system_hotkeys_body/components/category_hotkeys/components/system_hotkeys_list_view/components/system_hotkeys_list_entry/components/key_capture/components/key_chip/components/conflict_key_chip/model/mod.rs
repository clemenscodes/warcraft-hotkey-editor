use super::view::ConflictKeyChipView;
use crate::components::app::components::shell::components::tooltip::TooltipPlacement;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictKeyChipModel {
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
}

impl From<&ConflictKeyChipView> for ConflictKeyChipModel {
    fn from(view: &ConflictKeyChipView) -> Self {
        let ConflictKeyChipView {
            label,
            onclick,
            tooltip_text,
            tooltip_placement,
        } = view.clone();
        Self {
            label,
            onclick,
            tooltip_text,
            tooltip_placement,
        }
    }
}

impl Layer for ConflictKeyChipModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictKeyChipModel {
    type View = ConflictKeyChipView;
}
