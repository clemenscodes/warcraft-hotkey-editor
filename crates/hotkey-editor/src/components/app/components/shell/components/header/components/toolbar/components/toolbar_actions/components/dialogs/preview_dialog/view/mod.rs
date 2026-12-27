use dioxus::prelude::Callback;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PreviewDialogView {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl Layer for PreviewDialogView {
    type Layer = PresentationLayer;
}

impl View for PreviewDialogView {}
