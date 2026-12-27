use super::view::PreviewDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewDialogModel {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&PreviewDialogView> for PreviewDialogModel {
    fn from(view: &PreviewDialogView) -> Self {
        let PreviewDialogView {
            open,
            on_open_change,
        } = view.clone();
        Self {
            open,
            on_open_change,
        }
    }
}

impl Layer for PreviewDialogModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewDialogModel {
    type View = PreviewDialogView;
}
