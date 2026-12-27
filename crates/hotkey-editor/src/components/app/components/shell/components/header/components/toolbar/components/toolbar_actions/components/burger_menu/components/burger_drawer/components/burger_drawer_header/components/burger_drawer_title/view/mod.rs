use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BurgerDrawerTitleView {
    pub title: &'static str,
}

impl Layer for BurgerDrawerTitleView {
    type Layer = PresentationLayer;
}

impl View for BurgerDrawerTitleView {}
