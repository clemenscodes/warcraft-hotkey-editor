use super::view::UndoItemView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UndoItemModel {
    pub on_close: EventHandler<()>,
}

impl From<&UndoItemView> for UndoItemModel {
    fn from(view: &UndoItemView) -> Self {
        let UndoItemView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for UndoItemModel {
    type Layer = PresentationLayer;
}

impl Model for UndoItemModel {
    type View = UndoItemView;
}
