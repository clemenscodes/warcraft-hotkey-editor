use super::view::SearchDialogFiltersView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchDialogFiltersModel {
    pub departure_state: bool,
}

impl From<&SearchDialogFiltersView> for SearchDialogFiltersModel {
    fn from(view: &SearchDialogFiltersView) -> Self {
        let SearchDialogFiltersView { departure_state } = *view;
        Self { departure_state }
    }
}

impl Layer for SearchDialogFiltersModel {
    type Layer = PresentationLayer;
}

impl Model for SearchDialogFiltersModel {
    type View = SearchDialogFiltersView;
}
