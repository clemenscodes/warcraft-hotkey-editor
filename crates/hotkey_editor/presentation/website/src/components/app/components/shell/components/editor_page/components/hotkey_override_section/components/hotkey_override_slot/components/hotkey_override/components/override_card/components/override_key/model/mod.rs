use super::view::OverrideKeyView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct OverrideKeyModel {
    pub label: String,
    pub edit_state: bool,
    pub special_state: bool,
    pub title: String,
    pub activate_handler: EventHandler<()>,
}

impl From<&OverrideKeyView> for OverrideKeyModel {
    fn from(view: &OverrideKeyView) -> Self {
        let OverrideKeyView {
            label,
            edit_state,
            special_state,
            title,
            activate_handler,
        } = view.clone();
        Self {
            label,
            edit_state,
            special_state,
            title,
            activate_handler,
        }
    }
}

impl Layer for OverrideKeyModel {
    type Layer = PresentationLayer;
}

impl Model for OverrideKeyModel {
    type View = OverrideKeyView;
}
