use super::view::NormalOverrideKeyView;
use crate::components::app::components::shell::components::shared::editable_keycap::EditableKeycapState;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct NormalOverrideKeyModel {
    #[props(into)]
    pub label: String,
    pub state: EditableKeycapState,
    #[props(into)]
    pub title: String,
    pub on_activate: EventHandler<()>,
}

impl From<&NormalOverrideKeyView> for NormalOverrideKeyModel {
    fn from(view: &NormalOverrideKeyView) -> Self {
        let NormalOverrideKeyView {
            label,
            state,
            title,
            on_activate,
        } = view.clone();
        Self {
            label,
            state,
            title,
            on_activate,
        }
    }
}

impl Layer for NormalOverrideKeyModel {
    type Layer = PresentationLayer;
}

impl Model for NormalOverrideKeyModel {
    type View = NormalOverrideKeyView;
}
