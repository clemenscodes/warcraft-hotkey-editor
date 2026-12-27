use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PlanCountsView {
    pub moves_text: String,
    pub unresolved_count: usize,
}

impl Layer for PlanCountsView {
    type Layer = PresentationLayer;
}

impl View for PlanCountsView {}
