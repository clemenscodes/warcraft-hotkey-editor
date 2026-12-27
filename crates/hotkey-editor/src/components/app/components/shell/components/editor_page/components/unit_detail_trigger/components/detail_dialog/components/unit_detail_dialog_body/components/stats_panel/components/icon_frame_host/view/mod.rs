use dioxus::prelude::Asset;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct IconFrameHostView {
    pub src: Asset,
    pub alt: String,
}

impl Layer for IconFrameHostView {
    type Layer = PresentationLayer;
}

impl View for IconFrameHostView {}
