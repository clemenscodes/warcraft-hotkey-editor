use super::view::PreviewGridHeadingView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewGridHeadingModel {
    pub heading: &'static str,
}

impl From<&PreviewGridHeadingView> for PreviewGridHeadingModel {
    fn from(view: &PreviewGridHeadingView) -> Self {
        let PreviewGridHeadingView { heading } = view.clone();
        Self { heading }
    }
}

impl Layer for PreviewGridHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewGridHeadingModel {
    type View = PreviewGridHeadingView;
}
