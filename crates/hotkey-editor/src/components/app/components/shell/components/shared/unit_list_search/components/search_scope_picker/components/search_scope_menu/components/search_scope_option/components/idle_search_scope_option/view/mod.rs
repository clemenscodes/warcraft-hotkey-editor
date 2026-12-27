use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct IdleSearchScopeOptionView {
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for IdleSearchScopeOptionView {
    type Layer = PresentationLayer;
}

impl View for IdleSearchScopeOptionView {}
