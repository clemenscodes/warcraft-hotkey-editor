use dioxus::prelude::Asset;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct StatIconImgView {
    pub src: Asset,
    pub alt: String,
}

impl Layer for StatIconImgView {
    type Layer = PresentationLayer;
}

impl View for StatIconImgView {}
