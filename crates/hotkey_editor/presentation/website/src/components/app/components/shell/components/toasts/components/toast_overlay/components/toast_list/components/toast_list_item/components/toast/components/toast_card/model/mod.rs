use super::view::ToastCardView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ToastCardModel {
    pub icon: &'static str,
    pub title: String,
    pub description: Option<String>,
    pub identity: Identifier,
    pub remove_handler: Callback<Identifier>,
}

impl From<&ToastCardView> for ToastCardModel {
    fn from(view: &ToastCardView) -> Self {
        let ToastCardView {
            icon,
            title,
            description,
            identity,
            remove_handler,
        } = view.clone();
        Self {
            icon,
            title,
            description,
            identity,
            remove_handler,
        }
    }
}

impl Layer for ToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for ToastCardModel {
    type View = ToastCardView;
}
