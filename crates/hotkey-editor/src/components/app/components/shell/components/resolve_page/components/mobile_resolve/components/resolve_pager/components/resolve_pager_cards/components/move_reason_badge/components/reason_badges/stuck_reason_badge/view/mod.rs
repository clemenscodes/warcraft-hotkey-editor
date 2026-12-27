use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct StuckReasonBadgeView {
    pub label: String,
}

impl Layer for StuckReasonBadgeView {
    type Layer = PresentationLayer;
}

impl View for StuckReasonBadgeView {}
