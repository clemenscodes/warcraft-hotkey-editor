use super::view::HelpDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HelpDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&HelpDialogView> for HelpDialogModel {
    fn from(view: &HelpDialogView) -> Self {
        let HelpDialogView {
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for HelpDialogModel {
    type Layer = PresentationLayer;
}

impl Model for HelpDialogModel {
    type View = HelpDialogView;
}
