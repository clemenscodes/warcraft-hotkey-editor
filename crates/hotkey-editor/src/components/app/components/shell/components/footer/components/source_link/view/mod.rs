use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SourceLinkView {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Option<&'static str>,
}

impl Layer for SourceLinkView {
    type Layer = PresentationLayer;
}

impl View for SourceLinkView {}
