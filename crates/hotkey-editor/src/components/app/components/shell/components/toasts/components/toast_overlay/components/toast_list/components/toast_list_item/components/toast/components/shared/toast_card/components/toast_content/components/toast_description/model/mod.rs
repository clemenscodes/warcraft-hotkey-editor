use super::view::ToastDescriptionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastDescriptionModel {
    pub description: Option<String>,
}

impl From<&ToastDescriptionView> for ToastDescriptionModel {
    fn from(view: &ToastDescriptionView) -> Self {
        let ToastDescriptionView { description } = view.clone();
        Self { description }
    }
}

impl Layer for ToastDescriptionModel {
    type Layer = PresentationLayer;
}

impl Model for ToastDescriptionModel {
    type View = ToastDescriptionView;
}
