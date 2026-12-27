use super::view::BurgerMenuGroupView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerMenuGroupModel {
    pub on_close: EventHandler<()>,
}

impl From<&BurgerMenuGroupView> for BurgerMenuGroupModel {
    fn from(view: &BurgerMenuGroupView) -> Self {
        let BurgerMenuGroupView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for BurgerMenuGroupModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerMenuGroupModel {
    type View = BurgerMenuGroupView;
}
