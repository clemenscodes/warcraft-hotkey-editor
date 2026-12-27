use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct InfoIntroView {
    pub intro: &'static str,
}

impl Layer for InfoIntroView {
    type Layer = PresentationLayer;
}

impl View for InfoIntroView {}
