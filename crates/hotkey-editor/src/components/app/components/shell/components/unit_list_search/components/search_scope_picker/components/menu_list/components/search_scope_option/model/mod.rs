use super::view::SearchScopeOptionView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchScopeOptionModel {
    #[props(into)]
    pub label: String,
    pub is_active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SearchScopeOptionView> for SearchScopeOptionModel {
    fn from(view: &SearchScopeOptionView) -> Self {
        let SearchScopeOptionView {
            label,
            is_active,
            onclick,
        } = view.clone();
        Self {
            label,
            is_active,
            onclick,
        }
    }
}

impl Layer for SearchScopeOptionModel {
    type Layer = PresentationLayer;
}

impl Model for SearchScopeOptionModel {
    type View = SearchScopeOptionView;
}
