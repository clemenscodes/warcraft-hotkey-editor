use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MultiplierValueView {
    pub multiplier: f32,
}

impl Layer for MultiplierValueView {
    type Layer = PresentationLayer;
}

impl View for MultiplierValueView {}
