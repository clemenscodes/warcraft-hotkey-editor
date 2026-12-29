use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FollowerIconView {
    pub source: String,
    pub alternative: String,
}

impl Layer for FollowerIconView {
    type Layer = PresentationLayer;
}

impl View for FollowerIconView {}
