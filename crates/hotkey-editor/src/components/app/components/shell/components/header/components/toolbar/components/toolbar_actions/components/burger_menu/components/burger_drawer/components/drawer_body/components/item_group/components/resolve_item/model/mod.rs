use super::view::ResolveItemView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolveItemModel {
    pub on_close: EventHandler<()>,
}

impl From<&ResolveItemView> for ResolveItemModel {
    fn from(view: &ResolveItemView) -> Self {
        let ResolveItemView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for ResolveItemModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveItemModel {
    type View = ResolveItemView;
}
