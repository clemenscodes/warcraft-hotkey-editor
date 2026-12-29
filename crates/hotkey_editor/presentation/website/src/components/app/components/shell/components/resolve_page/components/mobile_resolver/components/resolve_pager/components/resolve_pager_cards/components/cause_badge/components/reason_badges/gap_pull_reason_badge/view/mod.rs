use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct GapPullReasonBadgeView {
    #[props(into)]
    pub label: String,
}

impl Layer for GapPullReasonBadgeView {
    type Layer = PresentationLayer;
}

impl View for GapPullReasonBadgeView {}
