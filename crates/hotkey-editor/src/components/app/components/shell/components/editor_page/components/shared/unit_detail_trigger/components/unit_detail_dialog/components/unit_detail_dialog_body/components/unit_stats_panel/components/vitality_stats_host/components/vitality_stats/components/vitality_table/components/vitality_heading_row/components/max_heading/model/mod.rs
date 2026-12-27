use super::view::MaxHeadingView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MaxHeadingModel {
    pub text: &'static str,
}

impl From<&MaxHeadingView> for MaxHeadingModel {
    fn from(view: &MaxHeadingView) -> Self {
        let MaxHeadingView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MaxHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for MaxHeadingModel {
    type View = MaxHeadingView;
}
