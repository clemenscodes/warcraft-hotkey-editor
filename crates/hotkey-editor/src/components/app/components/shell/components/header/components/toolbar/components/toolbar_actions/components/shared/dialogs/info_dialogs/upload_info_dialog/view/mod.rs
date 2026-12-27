use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UploadInfoDialogView {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl Layer for UploadInfoDialogView {
    type Layer = PresentationLayer;
}

impl View for UploadInfoDialogView {}
