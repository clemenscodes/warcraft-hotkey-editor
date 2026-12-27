use super::view::OverrideKeyView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct OverrideKeyModel {
    #[props(into)]
    pub label: String,
    pub edit_state: bool,
    pub is_special: bool,
    #[props(into)]
    pub title: String,
    pub on_activate: EventHandler<()>,
}

impl From<&OverrideKeyView> for OverrideKeyModel {
    fn from(view: &OverrideKeyView) -> Self {
        let OverrideKeyView {
            label,
            edit_state,
            is_special,
            title,
            on_activate,
        } = view.clone();
        Self {
            label,
            edit_state,
            is_special,
            title,
            on_activate,
        }
    }
}

impl Layer for OverrideKeyModel {
    type Layer = PresentationLayer;
}

impl Model for OverrideKeyModel {
    type View = OverrideKeyView;
}
