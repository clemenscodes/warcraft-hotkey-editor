use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CategoryChevronView {
    pub is_collapsed: bool,
}

impl Layer for CategoryChevronView {
    type Layer = PresentationLayer;
}

impl View for CategoryChevronView {}
