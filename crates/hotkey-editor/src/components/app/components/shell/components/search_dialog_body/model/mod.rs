use super::view::SearchDialogBodyView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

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
