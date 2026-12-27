use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SearchDialogScrimView {
    pub onclick: EventHandler<MouseEvent>,
    pub departure_state: bool,
}

impl Layer for SearchDialogScrimView {
    type Layer = PresentationLayer;
}

impl View for SearchDialogScrimView {}
