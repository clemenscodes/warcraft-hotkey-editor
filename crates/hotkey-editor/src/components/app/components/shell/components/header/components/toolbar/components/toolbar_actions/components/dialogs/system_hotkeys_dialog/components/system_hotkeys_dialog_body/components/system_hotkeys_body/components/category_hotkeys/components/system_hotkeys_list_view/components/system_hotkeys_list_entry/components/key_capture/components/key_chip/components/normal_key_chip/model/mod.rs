use super::view::NormalKeyChipView;
use crate::components::app::components::shell::components::tooltip::TooltipPlacement;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct NormalKeyChipModel {
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_placement: TooltipPlacement,
}

impl From<&NormalKeyChipView> for NormalKeyChipModel {
    fn from(view: &NormalKeyChipView) -> Self {
        let NormalKeyChipView {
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

impl Layer for NormalKeyChipModel {
    type Layer = PresentationLayer;
}

impl Model for NormalKeyChipModel {
    type View = NormalKeyChipView;
}
