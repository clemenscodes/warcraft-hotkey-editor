use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BurgerResolveItemView {
    pub on_close: EventHandler<()>,
}

impl Layer for BurgerResolveItemView {
    type Layer = PresentationLayer;
}

impl View for BurgerResolveItemView {}
