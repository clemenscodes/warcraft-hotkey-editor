use super::view::BurgerDrawerView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerDrawerModel {
    pub on_close: EventHandler<()>,
}

impl From<&BurgerDrawerView> for BurgerDrawerModel {
    fn from(view: &BurgerDrawerView) -> Self {
        let BurgerDrawerView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for BurgerDrawerModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerDrawerModel {
    type View = BurgerDrawerView;
}
