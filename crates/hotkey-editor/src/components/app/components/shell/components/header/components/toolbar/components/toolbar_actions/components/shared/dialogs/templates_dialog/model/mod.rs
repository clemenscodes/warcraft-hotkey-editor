use super::view::TemplatesDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TemplatesDialogModel {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&TemplatesDialogView> for TemplatesDialogModel {
    fn from(view: &TemplatesDialogView) -> Self {
        let TemplatesDialogView {
            open,
            on_open_change,
        } = view.clone();
        Self {
            open,
            on_open_change,
        }
    }
}

impl Layer for TemplatesDialogModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatesDialogModel {
    type View = TemplatesDialogView;
}
