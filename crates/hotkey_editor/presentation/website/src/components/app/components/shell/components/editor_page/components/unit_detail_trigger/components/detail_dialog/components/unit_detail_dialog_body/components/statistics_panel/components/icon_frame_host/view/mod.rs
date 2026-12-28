use dioxus::prelude::{Asset, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct IconFrameHostView {
    pub source: Asset,
    #[props(into)]
    pub alternative: String,
}

impl Layer for IconFrameHostView {
    type Layer = PresentationLayer;
}

impl View for IconFrameHostView {}
