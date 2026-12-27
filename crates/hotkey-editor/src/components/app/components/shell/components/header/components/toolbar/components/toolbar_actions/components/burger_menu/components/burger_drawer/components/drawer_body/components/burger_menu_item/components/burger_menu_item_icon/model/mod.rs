use super::view::BurgerMenuItemIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerMenuItemIconModel {
    pub svg: &'static str,
}

impl From<&BurgerMenuItemIconView> for BurgerMenuItemIconModel {
    fn from(view: &BurgerMenuItemIconView) -> Self {
        let BurgerMenuItemIconView { svg } = view.clone();
        Self { svg }
    }
}

impl Layer for BurgerMenuItemIconModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerMenuItemIconModel {
    type View = BurgerMenuItemIconView;
}
