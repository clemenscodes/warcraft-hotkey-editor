use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FooterLinkIconView {
    pub icon: Option<&'static str>,
}

impl Layer for FooterLinkIconView {
    type Layer = PresentationLayer;
}

impl View for FooterLinkIconView {}
