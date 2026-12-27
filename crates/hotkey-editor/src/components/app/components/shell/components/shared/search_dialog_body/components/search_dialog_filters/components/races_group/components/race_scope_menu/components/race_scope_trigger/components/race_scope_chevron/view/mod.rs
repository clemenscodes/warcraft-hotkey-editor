use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct RaceScopeChevronView {
    pub is_open: bool,
}

impl Layer for RaceScopeChevronView {
    type Layer = PresentationLayer;
}

impl View for RaceScopeChevronView {}
