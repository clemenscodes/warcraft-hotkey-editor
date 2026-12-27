use super::view::BurgerRedoItemView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerRedoItemModel {
    pub on_close: EventHandler<()>,
}

impl From<&BurgerRedoItemView> for BurgerRedoItemModel {
    fn from(view: &BurgerRedoItemView) -> Self {
        let BurgerRedoItemView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for BurgerRedoItemModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerRedoItemModel {
    type View = BurgerRedoItemView;
}
