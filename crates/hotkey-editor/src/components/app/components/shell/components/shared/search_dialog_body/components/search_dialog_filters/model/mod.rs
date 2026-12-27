use super::view::SearchDialogFiltersView;
use dioxus::prelude::*;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchDialogFiltersModel {
    pub leaving: bool,
}

impl From<&SearchDialogFiltersView> for SearchDialogFiltersModel {
    fn from(view: &SearchDialogFiltersView) -> Self {
        let SearchDialogFiltersView { leaving } = *view;
        Self { leaving }
    }
}

impl Layer for SearchDialogFiltersModel {
    type Layer = PresentationLayer;
}

impl Model for SearchDialogFiltersModel {
    type View = SearchDialogFiltersView;
}
