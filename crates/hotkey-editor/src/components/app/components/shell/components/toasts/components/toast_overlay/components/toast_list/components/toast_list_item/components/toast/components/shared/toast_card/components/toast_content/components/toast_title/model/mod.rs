use super::view::ToastTitleView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastTitleModel {
    pub title: String,
}

impl From<&ToastTitleView> for ToastTitleModel {
    fn from(view: &ToastTitleView) -> Self {
        let ToastTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for ToastTitleModel {
    type Layer = PresentationLayer;
}

impl Model for ToastTitleModel {
    type View = ToastTitleView;
}
