use super::view::BurgerDrawerBodyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerDrawerBodyModel {
    pub on_close: EventHandler<()>,
}

impl From<&BurgerDrawerBodyView> for BurgerDrawerBodyModel {
    fn from(view: &BurgerDrawerBodyView) -> Self {
        let BurgerDrawerBodyView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for BurgerDrawerBodyModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerDrawerBodyModel {
    type View = BurgerDrawerBodyView;
}
