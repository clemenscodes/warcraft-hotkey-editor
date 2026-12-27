use super::view::SystemHotkeysListEntryLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysListEntryLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&SystemHotkeysListEntryLabelView> for SystemHotkeysListEntryLabelModel {
    fn from(view: &SystemHotkeysListEntryLabelView) -> Self {
        let SystemHotkeysListEntryLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for SystemHotkeysListEntryLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysListEntryLabelModel {
    type View = SystemHotkeysListEntryLabelView;
}
