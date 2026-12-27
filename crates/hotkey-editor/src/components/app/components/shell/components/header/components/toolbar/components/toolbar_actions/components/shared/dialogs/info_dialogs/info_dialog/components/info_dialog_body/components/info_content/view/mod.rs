use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct InfoContentView {
    pub intro: &'static str,
    pub warning: Option<&'static str>,
}

impl Layer for InfoContentView {
    type Layer = PresentationLayer;
}

impl View for InfoContentView {}
