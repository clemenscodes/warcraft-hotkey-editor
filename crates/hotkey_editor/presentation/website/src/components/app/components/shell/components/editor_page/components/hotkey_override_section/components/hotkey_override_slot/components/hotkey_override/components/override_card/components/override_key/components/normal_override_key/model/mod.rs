use super::view::NormalOverrideKeyView;
use crate::components::app::components::shell::components::editable_keycap::EditableKeycapState;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct NormalOverrideKeyModel {
    pub label: String,
    pub state: EditableKeycapState,
    pub title: String,
    pub activate_handler: EventHandler<()>,
}

impl From<&NormalOverrideKeyView> for NormalOverrideKeyModel {
    fn from(view: &NormalOverrideKeyView) -> Self {
        let NormalOverrideKeyView {
            label,
            state,
            title,
            activate_handler,
        } = view.clone();
        Self {
            label,
            state,
            title,
            activate_handler,
        }
    }
}

impl Layer for NormalOverrideKeyModel {
    type Layer = PresentationLayer;
}

impl Model for NormalOverrideKeyModel {
    type View = NormalOverrideKeyView;
}
