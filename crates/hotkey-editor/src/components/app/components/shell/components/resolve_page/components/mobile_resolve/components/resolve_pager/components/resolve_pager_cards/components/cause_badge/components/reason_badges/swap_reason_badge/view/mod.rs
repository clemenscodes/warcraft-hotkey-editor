use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SwapReasonBadgeView {
    pub label: String,
}

impl Layer for SwapReasonBadgeView {
    type Layer = PresentationLayer;
}

impl View for SwapReasonBadgeView {}
