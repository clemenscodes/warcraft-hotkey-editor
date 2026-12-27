use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ApplyButtonView {
    pub run_state: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for ApplyButtonView {
    type Layer = PresentationLayer;
}

impl View for ApplyButtonView {}
