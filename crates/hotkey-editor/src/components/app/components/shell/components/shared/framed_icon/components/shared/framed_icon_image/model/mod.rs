use super::view::FramedIconImageView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FramedIconImageModel {
    #[props(into)]
    pub source: String,
    #[props(into)]
    pub alt: String,
}

impl From<&FramedIconImageView> for FramedIconImageModel {
    fn from(view: &FramedIconImageView) -> Self {
        let FramedIconImageView { source, alt } = view.clone();
        Self { source, alt }
    }
}

impl Layer for FramedIconImageModel {
    type Layer = PresentationLayer;
}

impl Model for FramedIconImageModel {
    type View = FramedIconImageView;
}
