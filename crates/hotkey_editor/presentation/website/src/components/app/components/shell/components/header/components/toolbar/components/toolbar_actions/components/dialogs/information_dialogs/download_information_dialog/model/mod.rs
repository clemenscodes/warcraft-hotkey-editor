use super::view::DownloadInformationDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DownloadInformationDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&DownloadInformationDialogView> for DownloadInformationDialogModel {
    fn from(view: &DownloadInformationDialogView) -> Self {
        let DownloadInformationDialogView {
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for DownloadInformationDialogModel {
    type Layer = PresentationLayer;
}

impl Model for DownloadInformationDialogModel {
    type View = DownloadInformationDialogView;
}
