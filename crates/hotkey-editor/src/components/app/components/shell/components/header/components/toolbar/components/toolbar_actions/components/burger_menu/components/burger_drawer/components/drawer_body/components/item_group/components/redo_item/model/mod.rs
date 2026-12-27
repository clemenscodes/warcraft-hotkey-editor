use super::view::RedoItemView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RedoItemModel {
    pub on_close: EventHandler<()>,
}

impl From<&RedoItemView> for RedoItemModel {
    fn from(view: &RedoItemView) -> Self {
        let RedoItemView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for RedoItemModel {
    type Layer = PresentationLayer;
}

impl Model for RedoItemModel {
    type View = RedoItemView;
}
