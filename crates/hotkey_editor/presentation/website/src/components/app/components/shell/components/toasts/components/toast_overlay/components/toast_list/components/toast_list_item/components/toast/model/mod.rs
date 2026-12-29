use super::view::ToastView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ToastModel {
    pub record: Toast,
    pub remove_handler: Callback<Identifier>,
}

impl From<&ToastView> for ToastModel {
    fn from(view: &ToastView) -> Self {
        let ToastView {
            record,
            remove_handler,
        } = view.clone();
        Self {
            record,
            remove_handler,
        }
    }
}

impl Layer for ToastModel {
    type Layer = PresentationLayer;
}

impl Model for ToastModel {
    type View = ToastView;
}
