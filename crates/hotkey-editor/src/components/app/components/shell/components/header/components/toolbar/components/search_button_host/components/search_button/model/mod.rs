use super::view::SearchButtonView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchButtonModel {
    pub aria_expanded: Option<bool>,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SearchButtonView> for SearchButtonModel {
    fn from(view: &SearchButtonView) -> Self {
        let SearchButtonView {
            aria_expanded,
            onclick,
        } = view.clone();
        Self {
            aria_expanded,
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
