use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PlaceholderIconView {
    pub source: Option<String>,
    pub alt: String,
}

impl Layer for PlaceholderIconView {
    type Layer = PresentationLayer;
}

impl View for PlaceholderIconView {}
