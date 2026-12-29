use super::view::KeyChipView;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct KeyChipModel {
    pub conflict: bool,
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub tooltip_text: String,
    pub tooltip_position: TooltipPosition,
}

impl From<&KeyChipView> for KeyChipModel {
    fn from(view: &KeyChipView) -> Self {
        let KeyChipView {
            conflict,
            label,
            click_handler,
            tooltip_text,
            tooltip_position,
        } = view.clone();
        Self {
            conflict,
            label,
            click_handler,
            tooltip_text,
            tooltip_position,
        }
    }
}

impl Layer for KeyChipModel {
    type Layer = PresentationLayer;
}

impl Model for KeyChipModel {
    type View = KeyChipView;
}
