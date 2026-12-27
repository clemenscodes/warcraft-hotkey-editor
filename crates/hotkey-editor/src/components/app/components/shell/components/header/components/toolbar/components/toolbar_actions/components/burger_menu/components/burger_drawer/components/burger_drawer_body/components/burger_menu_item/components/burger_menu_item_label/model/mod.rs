use super::view::BurgerMenuItemLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerMenuItemLabelModel {
    pub text: String,
}

impl From<&BurgerMenuItemLabelView> for BurgerMenuItemLabelModel {
    fn from(view: &BurgerMenuItemLabelView) -> Self {
        let BurgerMenuItemLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for BurgerMenuItemLabelModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerMenuItemLabelModel {
    type View = BurgerMenuItemLabelView;
}
