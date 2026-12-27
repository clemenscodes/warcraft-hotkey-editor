use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SearchScopeOptionView {
    pub label: String,
    pub is_active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for SearchScopeOptionView {
    type Layer = PresentationLayer;
}

impl View for SearchScopeOptionView {}
