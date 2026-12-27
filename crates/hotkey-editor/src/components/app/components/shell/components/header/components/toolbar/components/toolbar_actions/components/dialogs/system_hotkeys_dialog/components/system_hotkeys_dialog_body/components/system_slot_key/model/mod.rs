use super::view::SystemSlotKeyView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemSlotKeyModel {
    #[props(into)]
    pub label: String,
    pub conflict: bool,
}

impl From<&SystemSlotKeyView> for SystemSlotKeyModel {
    fn from(view: &SystemSlotKeyView) -> Self {
        let SystemSlotKeyView { label, conflict } = view.clone();
        Self { label, conflict }
    }
}

impl Layer for SystemSlotKeyModel {
    type Layer = PresentationLayer;
}

impl Model for SystemSlotKeyModel {
    type View = SystemSlotKeyView;
}
