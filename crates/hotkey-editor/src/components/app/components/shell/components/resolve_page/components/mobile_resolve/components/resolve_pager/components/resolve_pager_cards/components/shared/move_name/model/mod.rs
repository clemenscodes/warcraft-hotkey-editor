use super::view::MoveNameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct MoveNameModel {
    #[props(into)]
    pub text: String,
    pub is_link: bool,
}

impl From<&MoveNameView> for MoveNameModel {
    fn from(view: &MoveNameView) -> Self {
        let MoveNameView { text, is_link } = view.clone();
        Self { text, is_link }
    }
}

impl Layer for MoveNameModel {
    type Layer = PresentationLayer;
}

impl Model for MoveNameModel {
    type View = MoveNameView;
}
