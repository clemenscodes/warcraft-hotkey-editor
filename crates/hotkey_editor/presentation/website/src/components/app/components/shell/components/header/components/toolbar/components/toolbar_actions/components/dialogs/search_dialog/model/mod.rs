use super::view::SearchDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SearchDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&SearchDialogView> for SearchDialogModel {
    fn from(view: &SearchDialogView) -> Self {
        let SearchDialogView {
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for SearchDialogModel {
    type Layer = PresentationLayer;
}

impl Model for SearchDialogModel {
    type View = SearchDialogView;
}
