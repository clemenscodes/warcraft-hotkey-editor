use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct TierSelectorView {
    pub show: bool,
    pub label: String,
    pub on_previous: EventHandler<()>,
    pub on_next: EventHandler<()>,
}

impl Layer for TierSelectorView {
    type Layer = PresentationLayer;
}

impl View for TierSelectorView {}
