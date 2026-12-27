use super::view::BurgerResolveItemView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerResolveItemModel {
    pub on_close: EventHandler<()>,
}

impl From<&BurgerResolveItemView> for BurgerResolveItemModel {
    fn from(view: &BurgerResolveItemView) -> Self {
        let BurgerResolveItemView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for BurgerResolveItemModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerResolveItemModel {
    type View = BurgerResolveItemView;
}
