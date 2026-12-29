use super::view::ToastListItemView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ToastListItemModel {
    pub record: Toast,
    pub remove_handler: Callback<Identifier>,
}

impl From<&ToastListItemView> for ToastListItemModel {
    fn from(view: &ToastListItemView) -> Self {
        let ToastListItemView {
            record,
            remove_handler,
        } = view.clone();
        Self {
            record,
            remove_handler,
        }
    }
}

impl Layer for ToastListItemModel {
    type Layer = PresentationLayer;
}

impl Model for ToastListItemModel {
    type View = ToastListItemView;
}
