use super::view::SearchDialogScrimView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchDialogScrimModel {
    pub onclick: EventHandler<MouseEvent>,
    pub departure_state: bool,
}

impl From<&SearchDialogScrimView> for SearchDialogScrimModel {
    fn from(view: &SearchDialogScrimView) -> Self {
        let SearchDialogScrimView {
            onclick,
            departure_state,
        } = view.clone();
        Self {
            onclick,
            departure_state,
        }
    }
}

impl Layer for SearchDialogScrimModel {
    type Layer = PresentationLayer;
}

impl Model for SearchDialogScrimModel {
    type View = SearchDialogScrimView;
}
