use super::view::BodyView;
use super::view::ContentModel;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BodyModel {
    pub content: ContentModel,
}

impl From<&BodyView> for BodyModel {
    fn from(view: &BodyView) -> Self {
        let BodyView { content } = view.clone();
        Self { content }
    }
}

impl Layer for BodyModel {
    type Layer = PresentationLayer;
}

impl Model for BodyModel {
    type View = BodyView;
}

impl ddd::Layered for BodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for BodyModel {
    type View = BodyView;
}
