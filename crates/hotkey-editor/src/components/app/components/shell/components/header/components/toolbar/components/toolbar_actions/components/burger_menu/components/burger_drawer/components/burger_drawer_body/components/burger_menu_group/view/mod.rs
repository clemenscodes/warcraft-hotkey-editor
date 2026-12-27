use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BurgerMenuGroupView {
    pub on_close: EventHandler<()>,
}

impl Layer for BurgerMenuGroupView {
    type Layer = PresentationLayer;
}

impl View for BurgerMenuGroupView {}
