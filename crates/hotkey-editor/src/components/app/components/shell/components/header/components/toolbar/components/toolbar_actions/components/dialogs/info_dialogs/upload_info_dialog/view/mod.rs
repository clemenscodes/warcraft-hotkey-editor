use dioxus::prelude::Callback;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UploadInfoDialogView {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl Layer for UploadInfoDialogView {
    type Layer = PresentationLayer;
}

impl View for UploadInfoDialogView {}
