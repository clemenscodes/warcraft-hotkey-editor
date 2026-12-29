use super::view::SearchDialogFiltersView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
