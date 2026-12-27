use super::view::KeyCapLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct KeyCapLabelModel {
    #[props(into)]
    pub label: String,
}

impl From<&KeyCapLabelView> for KeyCapLabelModel {
    fn from(view: &KeyCapLabelView) -> Self {
        let KeyCapLabelView { label } = view.clone();
        Self { label }
    }
}

impl Layer for KeyCapLabelModel {
    type Layer = PresentationLayer;
}

impl Model for KeyCapLabelModel {
    type View = KeyCapLabelView;
}
