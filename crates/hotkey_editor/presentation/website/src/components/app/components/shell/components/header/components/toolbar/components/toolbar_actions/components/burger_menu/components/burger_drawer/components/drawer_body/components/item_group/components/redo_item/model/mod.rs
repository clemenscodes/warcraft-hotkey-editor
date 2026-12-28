use super::view::RedoItemView;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct RedoItemModel {
    pub close_handler: EventHandler<()>,
}

impl From<&RedoItemView> for RedoItemModel {
    fn from(view: &RedoItemView) -> Self {
        let RedoItemView { close_handler } = view.clone();
        Self { close_handler }
    }
}

impl Layer for RedoItemModel {
    type Layer = PresentationLayer;
}

impl Model for RedoItemModel {
    type View = RedoItemView;
}
