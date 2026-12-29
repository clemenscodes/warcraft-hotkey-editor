use super::view::ToastCloseView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ToastCloseModel {
    pub identity: Identifier,
    pub remove_handler: Callback<Identifier>,
}

impl From<&ToastCloseView> for ToastCloseModel {
    fn from(view: &ToastCloseView) -> Self {
        let ToastCloseView {
            identity,
            remove_handler,
        } = view.clone();
        Self {
            identity,
            remove_handler,
        }
    }
}

impl Layer for ToastCloseModel {
    type Layer = PresentationLayer;
}

impl Model for ToastCloseModel {
    type View = ToastCloseView;
}
