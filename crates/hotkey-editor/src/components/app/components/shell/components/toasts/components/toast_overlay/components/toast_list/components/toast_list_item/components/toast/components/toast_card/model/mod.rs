use super::view::ToastCardView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct ToastCardModel {
    pub icon: &'static str,
    pub title: String,
    pub description: Option<String>,
    pub id: Identifier,
    pub on_remove: Callback<Identifier>,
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
