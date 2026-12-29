use super::view::SpecialOverrideKeyView;
use crate::components::app::components::shell::components::editable_keycap::EditableKeycapState;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SpecialOverrideKeyModel {
    pub label: String,
    pub state: EditableKeycapState,
    pub title: String,
    pub activate_handler: EventHandler<()>,
}

impl From<&SpecialOverrideKeyView> for SpecialOverrideKeyModel {
    fn from(view: &SpecialOverrideKeyView) -> Self {
        let SpecialOverrideKeyView {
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

impl Layer for SpecialOverrideKeyModel {
    type Layer = PresentationLayer;
}

impl Model for SpecialOverrideKeyModel {
    type View = SpecialOverrideKeyView;
}
