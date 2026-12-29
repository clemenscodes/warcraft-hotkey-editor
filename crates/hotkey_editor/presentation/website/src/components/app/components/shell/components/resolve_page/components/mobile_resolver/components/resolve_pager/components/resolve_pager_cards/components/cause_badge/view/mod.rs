use crate::components::app::components::shell::components::resolve_page::presentation::ReasonKind;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CauseBadgeView {
    pub kind: ReasonKind,
    #[props(into)]
    pub label: String,
}

impl Layer for CauseBadgeView {
    type Layer = PresentationLayer;
}

impl View for CauseBadgeView {}
