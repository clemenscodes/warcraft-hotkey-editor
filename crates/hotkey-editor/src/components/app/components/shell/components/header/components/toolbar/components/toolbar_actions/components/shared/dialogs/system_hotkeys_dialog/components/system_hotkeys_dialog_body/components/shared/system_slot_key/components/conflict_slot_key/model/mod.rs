use super::view::ConflictSlotKeyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictSlotKeyModel {
    #[props(into)]
    pub label: String,
}

impl From<&ConflictSlotKeyView> for ConflictSlotKeyModel {
    fn from(view: &ConflictSlotKeyView) -> Self {
        let ConflictSlotKeyView { label } = view.clone();
        Self { label }
    }
}

impl Layer for ConflictSlotKeyModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictSlotKeyModel {
    type View = ConflictSlotKeyView;
}
