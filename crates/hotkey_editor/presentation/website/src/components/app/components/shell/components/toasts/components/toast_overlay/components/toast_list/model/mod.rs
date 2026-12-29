use super::view::ToastListView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ToastListModel {
    pub toasts: Vec<Toast>,
    pub remove_handler: Callback<Identifier>,
}

impl From<&ToastListView> for ToastListModel {
    fn from(view: &ToastListView) -> Self {
        let ToastListView {
            toasts,
            remove_handler,
        } = view.clone();
        Self {
            toasts,
            remove_handler,
        }
    }
}

impl Layer for ToastListModel {
    type Layer = PresentationLayer;
}

impl Model for ToastListModel {
    type View = ToastListView;
}
