use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct DialogHeaderView {
    #[props(into)]
    pub title: String,
    pub close_handler: EventHandler<()>,
}

impl Layer for DialogHeaderView {
    type Layer = PresentationLayer;
}

impl View for DialogHeaderView {}
