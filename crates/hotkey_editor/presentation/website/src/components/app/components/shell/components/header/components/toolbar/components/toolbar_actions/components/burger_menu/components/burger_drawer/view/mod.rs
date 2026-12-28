use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerDrawerView {
    pub close_handler: EventHandler<()>,
}

impl Layer for BurgerDrawerView {
    type Layer = PresentationLayer;
}

impl View for BurgerDrawerView {}
