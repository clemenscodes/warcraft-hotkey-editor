use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FooterLinkView {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Option<&'static str>,
}

impl Layer for FooterLinkView {
    type Layer = PresentationLayer;
}

impl View for FooterLinkView {}
