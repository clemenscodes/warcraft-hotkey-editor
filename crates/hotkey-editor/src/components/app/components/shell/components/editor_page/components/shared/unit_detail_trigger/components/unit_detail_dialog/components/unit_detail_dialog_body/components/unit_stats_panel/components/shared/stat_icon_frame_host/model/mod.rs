use super::view::StatIconFrameHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StatIconFrameHostModel {
    pub src: Asset,
    #[props(into)]
    pub alt: String,
}

impl From<&StatIconFrameHostView> for StatIconFrameHostModel {
    fn from(view: &StatIconFrameHostView) -> Self {
        let StatIconFrameHostView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for StatIconFrameHostModel {
    type Layer = PresentationLayer;
}

impl Model for StatIconFrameHostModel {
    type View = StatIconFrameHostView;
}
