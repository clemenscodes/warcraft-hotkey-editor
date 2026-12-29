use dioxus::prelude::{Callback, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct CloseButtonHostView {
    pub identity: Identifier,
    pub remove_handler: Callback<Identifier>,
}

impl Layer for CloseButtonHostView {
    type Layer = PresentationLayer;
}

impl View for CloseButtonHostView {}
