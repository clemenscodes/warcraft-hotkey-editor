use super::icon_radius::IconRadius;
use super::view::FramedIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FramedIconModel {
    pub src: Option<String>,
    #[props(into)]
    pub alt: String,
    pub radius: IconRadius,
    pub hover_glow: bool,
    pub placeholder: bool,
}

impl From<&FramedIconView> for FramedIconModel {
    fn from(view: &FramedIconView) -> Self {
        let FramedIconView {
            src,
            alt,
            radius,
            hover_glow,
            placeholder,
        } = view.clone();
        Self {
            src,
            alt,
            radius,
            hover_glow,
            placeholder,
        }
    }
}

impl Layer for FramedIconModel {
    type Layer = PresentationLayer;
}

impl Model for FramedIconModel {
    type View = FramedIconView;
}
