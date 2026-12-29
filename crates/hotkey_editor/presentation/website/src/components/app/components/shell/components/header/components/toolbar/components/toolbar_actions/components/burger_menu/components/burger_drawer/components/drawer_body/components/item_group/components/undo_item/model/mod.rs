use super::view::UndoItemView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UndoItemModel {
    pub close_handler: EventHandler<()>,
}

impl From<&UndoItemView> for UndoItemModel {
    fn from(view: &UndoItemView) -> Self {
        let UndoItemView { close_handler } = view.clone();
        Self { close_handler }
    }
}

impl Layer for UndoItemModel {
    type Layer = PresentationLayer;
}

impl Model for UndoItemModel {
    type View = UndoItemView;
}
