use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SearchDialogScrimView {
    pub onclick: EventHandler<MouseEvent>,
    pub leaving: bool,
}

impl Layer for SearchDialogScrimView {
    type Layer = PresentationLayer;
}

impl View for SearchDialogScrimView {}
