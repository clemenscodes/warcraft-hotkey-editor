use super::data::{INTRODUCTION, PRIMARY_LABEL, TITLE};
use super::model::UploadInformationDialogModel;
use crate::services::files::upload;
use dioxus::prelude::{Callback, EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct UploadInformationDialogPresentation {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
    pub(super) title: &'static str,
    pub(super) introduction: &'static str,
    pub(super) caution: Option<&'static str>,
    pub(super) primary_label: &'static str,
    pub(super) primary_handler: EventHandler<MouseEvent>,
}

impl From<&UploadInformationDialogModel> for UploadInformationDialogPresentation {
    fn from(props: &UploadInformationDialogModel) -> Self {
        let open_state = props.open_state;
        let open_change_handler = props.open_change_handler;
        let primary_change = open_change_handler;
        let primary_handler = EventHandler::new(move |_event: MouseEvent| {
            primary_change.call(false);
            upload::start_transfer();
        });
        let title = TITLE;
        let introduction = INTRODUCTION;
        let caution = None;
        let primary_label = PRIMARY_LABEL;
        Self {
            open_state,
            open_change_handler,
            title,
            introduction,
            caution,
            primary_label,
            primary_handler,
        }
    }
}

impl Layer for UploadInformationDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UploadInformationDialogPresentation {
    type Model = UploadInformationDialogModel;
}
