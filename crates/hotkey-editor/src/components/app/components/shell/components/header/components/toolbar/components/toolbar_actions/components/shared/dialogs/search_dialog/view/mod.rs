use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SearchDialogView {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl Layer for SearchDialogView {
    type Layer = PresentationLayer;
}

impl View for SearchDialogView {}
