use super::view::ErrorToastCardView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct ErrorToastCardModel {
    pub record: Toast,
    pub on_remove: Callback<Identifier>,
}

impl From<&ErrorToastCardView> for ErrorToastCardModel {
    fn from(view: &ErrorToastCardView) -> Self {
        let ErrorToastCardView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for ErrorToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for ErrorToastCardModel {
    type View = ErrorToastCardView;
}
