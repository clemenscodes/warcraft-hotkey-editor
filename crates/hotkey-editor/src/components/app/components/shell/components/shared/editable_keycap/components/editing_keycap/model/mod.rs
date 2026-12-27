use super::view::EditingKeycapView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct EditingKeycapModel {
    #[props(into)]
    pub label: String,
}

impl From<&EditingKeycapView> for EditingKeycapModel {
    fn from(view: &EditingKeycapView) -> Self {
        let EditingKeycapView { label } = view.clone();
        Self { label }
    }
}

impl Layer for EditingKeycapModel {
    type Layer = PresentationLayer;
}

impl Model for EditingKeycapModel {
    type View = EditingKeycapView;
}
