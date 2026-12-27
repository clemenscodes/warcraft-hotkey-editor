use super::view::BurgerCloseView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerCloseModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&BurgerCloseView> for BurgerCloseModel {
    fn from(view: &BurgerCloseView) -> Self {
        let BurgerCloseView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for BurgerCloseModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerCloseModel {
    type View = BurgerCloseView;
}
