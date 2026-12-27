use super::view::SystemHotkeysDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysDialogModel {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&SystemHotkeysDialogView> for SystemHotkeysDialogModel {
    fn from(view: &SystemHotkeysDialogView) -> Self {
        let SystemHotkeysDialogView {
            open,
            on_open_change,
        } = view.clone();
        Self {
            open,
            on_open_change,
        }
    }
}

impl Layer for SystemHotkeysDialogModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysDialogModel {
    type View = SystemHotkeysDialogView;
}
