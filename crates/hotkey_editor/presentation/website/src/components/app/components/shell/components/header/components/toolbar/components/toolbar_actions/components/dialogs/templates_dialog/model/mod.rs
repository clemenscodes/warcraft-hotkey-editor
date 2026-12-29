use super::view::TemplatesDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TemplatesDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&TemplatesDialogView> for TemplatesDialogModel {
    fn from(view: &TemplatesDialogView) -> Self {
        let TemplatesDialogView {
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for TemplatesDialogModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatesDialogModel {
    type View = TemplatesDialogView;
}
