use super::view::ErrorToastCardView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ErrorToastCardModel {
    pub record: Toast,
    pub remove_handler: Callback<Identifier>,
}

impl From<&ErrorToastCardView> for ErrorToastCardModel {
    fn from(view: &ErrorToastCardView) -> Self {
        let ErrorToastCardView {
            record,
            remove_handler,
        } = view.clone();
        Self {
            record,
            remove_handler,
        }
    }
}

impl Layer for ErrorToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for ErrorToastCardModel {
    type View = ErrorToastCardView;
}
