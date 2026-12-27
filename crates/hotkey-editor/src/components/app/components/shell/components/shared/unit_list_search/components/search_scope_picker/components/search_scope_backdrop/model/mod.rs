use super::view::SearchScopeBackdropView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchScopeBackdropModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SearchScopeBackdropView> for SearchScopeBackdropModel {
    fn from(view: &SearchScopeBackdropView) -> Self {
        let SearchScopeBackdropView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for SearchScopeBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for SearchScopeBackdropModel {
    type View = SearchScopeBackdropView;
}
