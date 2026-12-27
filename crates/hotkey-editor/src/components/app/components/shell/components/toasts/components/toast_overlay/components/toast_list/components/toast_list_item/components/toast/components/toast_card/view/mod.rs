use dioxus::prelude::Callback;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ToastCardView {
    pub icon: &'static str,
    pub title: String,
    pub description: Option<String>,
    pub id: Identifier,
    pub on_remove: Callback<Identifier>,
}

impl Layer for ToastCardView {
    type Layer = PresentationLayer;
}

impl View for ToastCardView {}
