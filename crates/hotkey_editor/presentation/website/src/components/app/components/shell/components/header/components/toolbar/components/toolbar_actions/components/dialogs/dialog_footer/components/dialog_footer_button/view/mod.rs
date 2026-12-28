use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct DialogFooterButtonView {
    pub click_handler: EventHandler<MouseEvent>,
    #[props(into)]
    pub label: String,
}

impl Layer for DialogFooterButtonView {
    type Layer = PresentationLayer;
}

impl View for DialogFooterButtonView {}
