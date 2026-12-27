use super::view::BurgerDrawerHeaderView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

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
