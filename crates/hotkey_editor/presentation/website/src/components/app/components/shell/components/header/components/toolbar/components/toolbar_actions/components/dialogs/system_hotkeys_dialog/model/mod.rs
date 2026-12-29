use super::view::SystemHotkeysDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&SystemHotkeysDialogView> for SystemHotkeysDialogModel {
    fn from(view: &SystemHotkeysDialogView) -> Self {
        let SystemHotkeysDialogView {
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for SystemHotkeysDialogModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysDialogModel {
    type View = SystemHotkeysDialogView;
}
