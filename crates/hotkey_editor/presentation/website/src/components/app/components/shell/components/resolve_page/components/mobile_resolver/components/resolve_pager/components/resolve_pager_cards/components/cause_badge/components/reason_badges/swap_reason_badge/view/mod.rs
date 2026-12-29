use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SwapReasonBadgeView {
    #[props(into)]
    pub label: String,
}

impl Layer for SwapReasonBadgeView {
    type Layer = PresentationLayer;
}

impl View for SwapReasonBadgeView {}
