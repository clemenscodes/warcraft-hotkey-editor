use super::view::WarningToastCardView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct WarningToastCardModel {
    pub record: Toast,
    pub on_remove: Callback<Identifier>,
}

impl From<&WarningToastCardView> for WarningToastCardModel {
    fn from(view: &WarningToastCardView) -> Self {
        let WarningToastCardView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for WarningToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for WarningToastCardModel {
    type View = WarningToastCardView;
}
