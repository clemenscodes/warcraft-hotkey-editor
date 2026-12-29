use dioxus::prelude::{Callback, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct SuccessToastCardView {
    pub record: Toast,
    pub remove_handler: Callback<Identifier>,
}

impl Layer for SuccessToastCardView {
    type Layer = PresentationLayer;
}

impl View for SuccessToastCardView {}
