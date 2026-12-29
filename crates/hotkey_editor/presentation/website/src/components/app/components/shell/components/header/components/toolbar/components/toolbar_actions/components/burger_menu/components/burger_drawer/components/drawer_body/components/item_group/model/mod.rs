use super::view::ItemGroupView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ItemGroupModel {
    pub close_handler: EventHandler<()>,
}

impl From<&ItemGroupView> for ItemGroupModel {
    fn from(view: &ItemGroupView) -> Self {
        let ItemGroupView { close_handler } = view.clone();
        Self { close_handler }
    }
}

impl Layer for ItemGroupModel {
    type Layer = PresentationLayer;
}

impl Model for ItemGroupModel {
    type View = ItemGroupView;
}
