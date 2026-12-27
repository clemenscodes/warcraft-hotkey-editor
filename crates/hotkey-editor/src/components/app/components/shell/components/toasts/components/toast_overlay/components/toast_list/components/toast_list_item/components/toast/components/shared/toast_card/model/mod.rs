use super::view::ToastCardView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastCardModel {
    pub icon: &'static str,
    pub title: String,
    pub description: Option<String>,
    pub id: usize,
    pub on_remove: Callback<usize>,
}

impl From<&ToastCardView> for ToastCardModel {
    fn from(view: &ToastCardView) -> Self {
        let ToastCardView {
            icon,
            title,
            description,
            id,
            on_remove,
        } = view.clone();
        Self {
            icon,
            title,
            description,
            id,
            on_remove,
        }
    }
}

impl Layer for ToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for ToastCardModel {
    type View = ToastCardView;
}
