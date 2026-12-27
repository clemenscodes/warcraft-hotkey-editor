use super::view::ItemGroupView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ItemGroupModel {
    pub on_close: EventHandler<()>,
}

impl From<&ItemGroupView> for ItemGroupModel {
    fn from(view: &ItemGroupView) -> Self {
        let ItemGroupView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for ItemGroupModel {
    type Layer = PresentationLayer;
}

impl Model for ItemGroupModel {
    type View = ItemGroupView;
}
