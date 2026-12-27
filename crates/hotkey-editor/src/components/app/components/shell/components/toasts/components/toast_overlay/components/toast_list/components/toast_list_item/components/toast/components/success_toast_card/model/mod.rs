use super::view::SuccessToastCardView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct SuccessToastCardModel {
    pub record: Toast,
    pub on_remove: Callback<Identifier>,
}

impl From<&SuccessToastCardView> for SuccessToastCardModel {
    fn from(view: &SuccessToastCardView) -> Self {
        let SuccessToastCardView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for SuccessToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for SuccessToastCardModel {
    type View = SuccessToastCardView;
}
