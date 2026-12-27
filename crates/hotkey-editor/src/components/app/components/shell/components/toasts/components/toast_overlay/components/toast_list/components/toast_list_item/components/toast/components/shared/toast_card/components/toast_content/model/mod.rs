use super::view::ToastContentView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastContentModel {
    pub title: String,
    pub description: Option<String>,
}

impl From<&ToastContentView> for ToastContentModel {
    fn from(view: &ToastContentView) -> Self {
        let ToastContentView { title, description } = view.clone();
        Self { title, description }
    }
}

impl Layer for ToastContentModel {
    type Layer = PresentationLayer;
}

impl Model for ToastContentModel {
    type View = ToastContentView;
}
