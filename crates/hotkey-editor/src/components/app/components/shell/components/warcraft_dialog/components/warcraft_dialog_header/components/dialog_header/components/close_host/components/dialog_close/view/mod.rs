use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DialogCloseView {
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for DialogCloseView {
    type Layer = PresentationLayer;
}

impl View for DialogCloseView {}
