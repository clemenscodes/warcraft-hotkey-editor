use super::view::UploadInfoDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UploadInfoDialogModel {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&UploadInfoDialogView> for UploadInfoDialogModel {
    fn from(view: &UploadInfoDialogView) -> Self {
        let UploadInfoDialogView {
            open,
            on_open_change,
        } = view.clone();
        Self {
            open,
            on_open_change,
        }
    }
}

impl Layer for UploadInfoDialogModel {
    type Layer = PresentationLayer;
}

impl Model for UploadInfoDialogModel {
    type View = UploadInfoDialogView;
}
