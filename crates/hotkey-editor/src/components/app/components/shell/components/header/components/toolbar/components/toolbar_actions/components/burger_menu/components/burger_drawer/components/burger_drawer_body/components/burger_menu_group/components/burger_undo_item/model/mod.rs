use super::view::BurgerUndoItemView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerUndoItemModel {
    pub on_close: EventHandler<()>,
}

impl From<&BurgerUndoItemView> for BurgerUndoItemModel {
    fn from(view: &BurgerUndoItemView) -> Self {
        let BurgerUndoItemView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for BurgerUndoItemModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerUndoItemModel {
    type View = BurgerUndoItemView;
}
