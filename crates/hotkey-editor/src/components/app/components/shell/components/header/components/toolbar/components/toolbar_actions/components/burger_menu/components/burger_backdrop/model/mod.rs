use super::view::BurgerBackdropView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerBackdropModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&BurgerBackdropView> for BurgerBackdropModel {
    fn from(view: &BurgerBackdropView) -> Self {
        let BurgerBackdropView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for BurgerBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerBackdropModel {
    type View = BurgerBackdropView;
}
