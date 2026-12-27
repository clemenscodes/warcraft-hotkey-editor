use super::view::CloseButtonHostView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct CloseButtonHostModel {
    pub id: Identifier,
    pub on_remove: Callback<Identifier>,
}

impl From<&CloseButtonHostView> for CloseButtonHostModel {
    fn from(view: &CloseButtonHostView) -> Self {
        let CloseButtonHostView { id, on_remove } = view.clone();
        Self { id, on_remove }
    }
}

impl Layer for CloseButtonHostModel {
    type Layer = PresentationLayer;
}

impl Model for CloseButtonHostModel {
    type View = CloseButtonHostView;
}
