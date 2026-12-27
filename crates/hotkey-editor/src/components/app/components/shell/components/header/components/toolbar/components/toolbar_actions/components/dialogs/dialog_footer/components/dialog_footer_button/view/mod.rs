use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DialogFooterButtonView {
    pub onclick: EventHandler<MouseEvent>,
    pub label: String,
}

impl Layer for DialogFooterButtonView {
    type Layer = PresentationLayer;
}

impl View for DialogFooterButtonView {}
