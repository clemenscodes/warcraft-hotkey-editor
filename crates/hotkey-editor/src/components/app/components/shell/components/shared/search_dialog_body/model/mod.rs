use super::view::SearchDialogBodyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq, Default)]
pub struct SearchDialogBodyModel {}

impl From<&SearchDialogBodyView> for SearchDialogBodyModel {
    fn from(view: &SearchDialogBodyView) -> Self {
        let SearchDialogBodyView {} = view.clone();
        Self {}
    }
}

impl Layer for SearchDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for SearchDialogBodyModel {
    type View = SearchDialogBodyView;
}

impl ddd::Layered for SearchDialogBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for SearchDialogBodyModel {
    type View = SearchDialogBodyView;
}
