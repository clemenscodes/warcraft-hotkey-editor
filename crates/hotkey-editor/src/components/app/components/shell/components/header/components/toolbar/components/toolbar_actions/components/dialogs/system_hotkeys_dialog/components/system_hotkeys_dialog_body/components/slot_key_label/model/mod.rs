use super::view::SlotKeyLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SlotKeyLabelModel {
    #[props(into)]
    pub label: String,
    pub conflict: bool,
}

impl From<&SlotKeyLabelView> for SlotKeyLabelModel {
    fn from(view: &SlotKeyLabelView) -> Self {
        let SlotKeyLabelView { label, conflict } = view.clone();
        Self { label, conflict }
    }
}

impl Layer for SlotKeyLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SlotKeyLabelModel {
    type View = SlotKeyLabelView;
}
