use super::view::CardNameView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CardNameModel {
    #[props(into)]
    pub name: String,
}

impl From<&CardNameView> for CardNameModel {
    fn from(view: &CardNameView) -> Self {
        let CardNameView { name } = view.clone();
        Self { name }
    }
}

impl Layer for CardNameModel {
    type Layer = PresentationLayer;
}

impl Model for CardNameModel {
    type View = CardNameView;
}
