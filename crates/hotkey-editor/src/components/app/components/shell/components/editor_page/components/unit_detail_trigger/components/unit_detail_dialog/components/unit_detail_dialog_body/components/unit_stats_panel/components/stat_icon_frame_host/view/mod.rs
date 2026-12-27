use dioxus::prelude::Asset;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct StatIconFrameHostView {
    pub src: Asset,
    pub alt: String,
}

impl Layer for StatIconFrameHostView {
    type Layer = PresentationLayer;
}

impl View for StatIconFrameHostView {}
