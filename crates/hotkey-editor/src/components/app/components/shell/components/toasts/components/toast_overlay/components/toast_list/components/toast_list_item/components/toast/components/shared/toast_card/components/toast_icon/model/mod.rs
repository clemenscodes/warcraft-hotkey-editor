use super::view::ToastIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastIconModel {
    pub icon: &'static str,
}

impl From<&ToastIconView> for ToastIconModel {
    fn from(view: &ToastIconView) -> Self {
        let ToastIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for ToastIconModel {
    type Layer = PresentationLayer;
}

impl Model for ToastIconModel {
    type View = ToastIconView;
}
