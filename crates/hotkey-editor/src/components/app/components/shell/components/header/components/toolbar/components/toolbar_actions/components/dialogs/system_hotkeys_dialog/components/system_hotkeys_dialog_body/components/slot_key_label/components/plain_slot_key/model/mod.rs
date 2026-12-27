use super::view::PlainSlotKeyView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PlainSlotKeyModel {
    #[props(into)]
    pub label: String,
}

impl From<&PlainSlotKeyView> for PlainSlotKeyModel {
    fn from(view: &PlainSlotKeyView) -> Self {
        let PlainSlotKeyView { label } = view.clone();
        Self { label }
    }
}

impl Layer for PlainSlotKeyModel {
    type Layer = PresentationLayer;
}

impl Model for PlainSlotKeyModel {
    type View = PlainSlotKeyView;
}
