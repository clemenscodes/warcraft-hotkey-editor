use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UploadInformationDialogView {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl Layer for UploadInformationDialogView {
    type Layer = PresentationLayer;
}

impl View for UploadInformationDialogView {}
