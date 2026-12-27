use super::view::RegenerationHeadingView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RegenerationHeadingModel {
    pub text: &'static str,
}

impl From<&RegenerationHeadingView> for RegenerationHeadingModel {
    fn from(view: &RegenerationHeadingView) -> Self {
        let RegenerationHeadingView { text } = view.clone();
        Self { text }
    }
}

impl Layer for RegenerationHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for RegenerationHeadingModel {
    type View = RegenerationHeadingView;
}
