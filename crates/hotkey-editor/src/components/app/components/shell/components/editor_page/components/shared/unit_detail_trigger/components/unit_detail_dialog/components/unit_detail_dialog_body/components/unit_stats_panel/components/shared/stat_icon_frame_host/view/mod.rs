use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct StatIconFrameHostView {
    pub src: Asset,
    pub alt: String,
}

impl Layer for StatIconFrameHostView {
    type Layer = PresentationLayer;
}

impl View for StatIconFrameHostView {}
