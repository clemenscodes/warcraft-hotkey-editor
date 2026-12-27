use super::view::HelpDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HelpDialogModel {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&HelpDialogView> for HelpDialogModel {
    fn from(view: &HelpDialogView) -> Self {
        let HelpDialogView {
            open,
            on_open_change,
        } = view.clone();
        Self {
            open,
            on_open_change,
        }
    }
}

impl Layer for HelpDialogModel {
    type Layer = PresentationLayer;
}

impl Model for HelpDialogModel {
    type View = HelpDialogView;
}
