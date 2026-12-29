use super::data::{CAUTION, INTRODUCTION, PRIMARY_LABEL, TITLE};
use super::model::DownloadInformationDialogModel;
use crate::services::custom_keys::context::use_custom_keys_service;
use crate::services::files::download;
use dioxus::prelude::{Callback, EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct DownloadInformationDialogPresentation {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
    pub(super) title: &'static str,
    pub(super) introduction: &'static str,
    pub(super) caution: Option<&'static str>,
    pub(super) primary_label: &'static str,
    pub(super) primary_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_download_information_dialog(
    props: &DownloadInformationDialogModel,
) -> DownloadInformationDialogPresentation {
    let custom_keys_service = use_custom_keys_service();
    let open_state = props.open_state;
    let open_change_handler = props.open_change_handler;
    let primary_change = open_change_handler;
    let primary_handler = EventHandler::new(move |_event: MouseEvent| {
        primary_change.call(false);
        let text = custom_keys_service.exported_text();
        download::start_transfer("CustomKeys.txt", &text);
    });
    let title = TITLE;
    let introduction = INTRODUCTION;
    let caution = Some(CAUTION);
    let primary_label = PRIMARY_LABEL;
    DownloadInformationDialogPresentation {
        open_state,
        open_change_handler,
        title,
        introduction,
        caution,
        primary_label,
        primary_handler,
    }
}

impl Layer for DownloadInformationDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for DownloadInformationDialogPresentation {
    type Model = DownloadInformationDialogModel;
}
