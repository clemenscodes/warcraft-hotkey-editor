use dioxus::prelude::Callback;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ErrorToastCardView {
    pub record: Toast,
    pub on_remove: Callback<Identifier>,
}

impl Layer for ErrorToastCardView {
    type Layer = PresentationLayer;
}

impl View for ErrorToastCardView {}
