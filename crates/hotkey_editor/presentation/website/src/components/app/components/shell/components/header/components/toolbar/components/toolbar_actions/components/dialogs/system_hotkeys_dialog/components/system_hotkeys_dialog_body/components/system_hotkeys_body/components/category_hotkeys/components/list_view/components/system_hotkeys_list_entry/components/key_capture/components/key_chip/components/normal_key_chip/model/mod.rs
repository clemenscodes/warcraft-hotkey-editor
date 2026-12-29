use super::view::NormalKeyChipView;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct NormalKeyChipModel {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
}

impl From<&NormalKeyChipView> for NormalKeyChipModel {
    fn from(view: &NormalKeyChipView) -> Self {
        let NormalKeyChipView {
            label,
            click_handler,
            tooltip_text,
            tooltip_position,
        } = view.clone();
        Self {
            label,
            click_handler,
            tooltip_text,
            tooltip_position,
        }
    }
}

impl Layer for NormalKeyChipModel {
    type Layer = PresentationLayer;
}

impl Model for NormalKeyChipModel {
    type View = NormalKeyChipView;
}
