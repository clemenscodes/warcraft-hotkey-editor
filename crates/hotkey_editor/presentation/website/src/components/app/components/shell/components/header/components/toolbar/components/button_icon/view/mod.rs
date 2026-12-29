use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ButtonIconView {
    pub icon: &'static str,
}

impl Layer for ButtonIconView {
    type Layer = PresentationLayer;
}

impl View for ButtonIconView {}
