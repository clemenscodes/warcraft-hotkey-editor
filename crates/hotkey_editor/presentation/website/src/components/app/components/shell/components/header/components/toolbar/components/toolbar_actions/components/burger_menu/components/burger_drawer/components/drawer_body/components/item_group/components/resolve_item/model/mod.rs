use super::view::ResolveItemView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ResolveItemModel {
    pub close_handler: EventHandler<()>,
}

impl From<&ResolveItemView> for ResolveItemModel {
    fn from(view: &ResolveItemView) -> Self {
        let ResolveItemView { close_handler } = view.clone();
        Self { close_handler }
    }
}

impl Layer for ResolveItemModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveItemModel {
    type View = ResolveItemView;
}
