use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct LosingCarrierBadgeView {
    pub count: usize,
}

impl Layer for LosingCarrierBadgeView {
    type Layer = PresentationLayer;
}

impl View for LosingCarrierBadgeView {}
