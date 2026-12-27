use super::view::SearchButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchButtonModel {
    pub expansion_state: Option<bool>,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SearchButtonView> for SearchButtonModel {
    fn from(view: &SearchButtonView) -> Self {
        let SearchButtonView {
            expansion_state,
            onclick,
        } = view.clone();
        Self {
            expansion_state,
            onclick,
        }
    }
}

impl Layer for SearchButtonModel {
    type Layer = PresentationLayer;
}

impl Model for SearchButtonModel {
    type View = SearchButtonView;
}
