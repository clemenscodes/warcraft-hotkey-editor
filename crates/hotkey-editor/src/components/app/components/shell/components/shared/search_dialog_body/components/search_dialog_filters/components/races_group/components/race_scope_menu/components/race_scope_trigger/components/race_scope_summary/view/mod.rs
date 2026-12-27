use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct RaceScopeSummaryView {
    pub summary: String,
}

impl Layer for RaceScopeSummaryView {
    type Layer = PresentationLayer;
}

impl View for RaceScopeSummaryView {}
