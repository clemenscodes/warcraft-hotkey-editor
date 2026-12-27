use super::view::EmptyMessageView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct EmptyMessageModel {
    #[props(into)]
    pub text: String,
}

impl From<&EmptyMessageView> for EmptyMessageModel {
    fn from(view: &EmptyMessageView) -> Self {
        let EmptyMessageView { text } = view.clone();
        Self { text }
    }
}

impl Layer for EmptyMessageModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyMessageModel {
    type View = EmptyMessageView;
}
