use super::view::ActiveStatValueView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveStatValueModel {
    #[props(into)]
    pub text: String,
}

impl From<&ActiveStatValueView> for ActiveStatValueModel {
    fn from(view: &ActiveStatValueView) -> Self {
        let ActiveStatValueView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ActiveStatValueModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveStatValueModel {
    type View = ActiveStatValueView;
}
