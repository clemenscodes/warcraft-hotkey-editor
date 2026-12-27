use super::view::InfoToastCardView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct InfoToastCardModel {
    pub record: Toast,
    pub on_remove: Callback<Identifier>,
}

impl From<&InfoToastCardView> for InfoToastCardModel {
    fn from(view: &InfoToastCardView) -> Self {
        let InfoToastCardView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for InfoToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for InfoToastCardModel {
    type View = InfoToastCardView;
}
