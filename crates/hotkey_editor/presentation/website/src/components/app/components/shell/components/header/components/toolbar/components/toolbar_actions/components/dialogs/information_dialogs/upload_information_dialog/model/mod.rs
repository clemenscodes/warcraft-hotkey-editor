use super::view::UploadInformationDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UploadInformationDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&UploadInformationDialogView> for UploadInformationDialogModel {
    fn from(view: &UploadInformationDialogView) -> Self {
        let UploadInformationDialogView {
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for UploadInformationDialogModel {
    type Layer = PresentationLayer;
}

impl Model for UploadInformationDialogModel {
    type View = UploadInformationDialogView;
}
