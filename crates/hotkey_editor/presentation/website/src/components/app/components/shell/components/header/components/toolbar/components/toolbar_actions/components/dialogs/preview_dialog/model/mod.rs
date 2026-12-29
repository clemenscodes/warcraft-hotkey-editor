use super::view::PreviewDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PreviewDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&PreviewDialogView> for PreviewDialogModel {
    fn from(view: &PreviewDialogView) -> Self {
        let PreviewDialogView {
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for PreviewDialogModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewDialogModel {
    type View = PreviewDialogView;
}
