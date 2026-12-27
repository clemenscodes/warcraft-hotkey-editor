use super::view::SearchDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchDialogModel {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&SearchDialogView> for SearchDialogModel {
    fn from(view: &SearchDialogView) -> Self {
        let SearchDialogView {
            open,
            on_open_change,
        } = view.clone();
        Self {
            open,
            on_open_change,
        }
    }
}

impl Layer for SearchDialogModel {
    type Layer = PresentationLayer;
}

impl Model for SearchDialogModel {
    type View = SearchDialogView;
}
