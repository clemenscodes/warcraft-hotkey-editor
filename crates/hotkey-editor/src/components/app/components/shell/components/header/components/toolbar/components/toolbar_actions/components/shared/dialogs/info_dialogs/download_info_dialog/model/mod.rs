use super::view::DownloadInfoDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DownloadInfoDialogModel {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&DownloadInfoDialogView> for DownloadInfoDialogModel {
    fn from(view: &DownloadInfoDialogView) -> Self {
        let DownloadInfoDialogView {
            open,
            on_open_change,
        } = view.clone();
        Self {
            open,
            on_open_change,
        }
    }
}

impl Layer for DownloadInfoDialogModel {
    type Layer = PresentationLayer;
}

impl Model for DownloadInfoDialogModel {
    type View = DownloadInfoDialogView;
}
