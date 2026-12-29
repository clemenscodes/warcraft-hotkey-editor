use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerMenuItemIconView {
    pub graphic: &'static str,
}

impl Layer for BurgerMenuItemIconView {
    type Layer = PresentationLayer;
}

impl View for BurgerMenuItemIconView {}
