use super::view::CloseButtonHostView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct CloseButtonHostModel {
    pub identity: Identifier,
    pub remove_handler: Callback<Identifier>,
}

impl From<&CloseButtonHostView> for CloseButtonHostModel {
    fn from(view: &CloseButtonHostView) -> Self {
        let CloseButtonHostView {
            identity,
            remove_handler,
        } = view.clone();
        Self {
            identity,
            remove_handler,
        }
    }
}

impl Layer for CloseButtonHostModel {
    type Layer = PresentationLayer;
}

impl Model for CloseButtonHostModel {
    type View = CloseButtonHostView;
}
