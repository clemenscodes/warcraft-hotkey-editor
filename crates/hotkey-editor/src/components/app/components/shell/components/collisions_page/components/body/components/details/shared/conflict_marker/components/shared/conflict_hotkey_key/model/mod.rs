use super::view::ConflictHotkeyKeyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictHotkeyKeyModel {
    #[props(into)]
    pub text: String,
}

impl From<&ConflictHotkeyKeyView> for ConflictHotkeyKeyModel {
    fn from(view: &ConflictHotkeyKeyView) -> Self {
        let ConflictHotkeyKeyView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ConflictHotkeyKeyModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictHotkeyKeyModel {
    type View = ConflictHotkeyKeyView;
}
