use super::view::SearchDialogScrimView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchDialogScrimModel {
    pub onclick: EventHandler<MouseEvent>,
    pub leaving: bool,
}

impl From<&SearchDialogScrimView> for SearchDialogScrimModel {
    fn from(view: &SearchDialogScrimView) -> Self {
        let SearchDialogScrimView { onclick, leaving } = view.clone();
        Self { onclick, leaving }
    }
}

impl Layer for SearchDialogScrimModel {
    type Layer = PresentationLayer;
}

impl Model for SearchDialogScrimModel {
    type View = SearchDialogScrimView;
}
