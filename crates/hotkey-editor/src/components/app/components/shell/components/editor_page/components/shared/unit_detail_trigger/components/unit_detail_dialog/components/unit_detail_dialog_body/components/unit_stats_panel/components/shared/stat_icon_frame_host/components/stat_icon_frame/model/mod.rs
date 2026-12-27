use super::view::StatIconFrameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StatIconFrameModel {
    pub src: Asset,
    #[props(into)]
    pub alt: String,
}

impl From<&StatIconFrameView> for StatIconFrameModel {
    fn from(view: &StatIconFrameView) -> Self {
        let StatIconFrameView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for StatIconFrameModel {
    type Layer = PresentationLayer;
}

impl Model for StatIconFrameModel {
    type View = StatIconFrameView;
}
