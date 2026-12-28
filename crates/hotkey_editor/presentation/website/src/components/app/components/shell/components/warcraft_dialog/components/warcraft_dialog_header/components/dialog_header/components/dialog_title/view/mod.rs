use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct DialogTitleView {
    #[props(into)]
    pub title: String,
}

impl Layer for DialogTitleView {
    type Layer = PresentationLayer;
}

impl View for DialogTitleView {}
