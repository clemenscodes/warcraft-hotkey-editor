use super::view::BurgerDrawerHeaderView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerDrawerHeaderModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&BurgerDrawerHeaderView> for BurgerDrawerHeaderModel {
    fn from(view: &BurgerDrawerHeaderView) -> Self {
        let BurgerDrawerHeaderView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for BurgerDrawerHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerDrawerHeaderModel {
    type View = BurgerDrawerHeaderView;
}
