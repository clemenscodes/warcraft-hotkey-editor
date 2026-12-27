use super::data::{CAUTION, INTRO, PRIMARY_LABEL, TITLE};
use super::model::DownloadInfoDialogModel;
use crate::services::customkeys::context::use_custom_keys_service;
use crate::services::files::download;
use dioxus::prelude::{Callback, EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

pub(super) struct DownloadInfoDialogPresentation {
    pub(super) open: bool,
    pub(super) on_open_change: Callback<bool>,
    pub(super) title: &'static str,
    pub(super) intro: &'static str,
    pub(super) caution: Option<&'static str>,
    pub(super) primary_label: &'static str,
    pub(super) on_primary: EventHandler<MouseEvent>,
}

pub(super) fn use_download_info_dialog(
    props: &DownloadInfoDialogModel,
) -> DownloadInfoDialogPresentation {
    let custom_keys_service = use_custom_keys_service();
    let open = props.open;
    let on_open_change = props.on_open_change;
    let primary_change = on_open_change;
    let on_primary = EventHandler::new(move |_event: MouseEvent| {
        primary_change.call(false);
        let text = custom_keys_service.exported_text();
        download::trigger("CustomKeys.txt", &text);
    });
    let title = TITLE;
    let intro = INTRO;
    let caution = Some(CAUTION);
    let primary_label = PRIMARY_LABEL;
    DownloadInfoDialogPresentation {
        open,
        on_open_change,
        title,
        intro,
        caution,
        primary_label,
        on_primary,
    }
}

impl Layer for DownloadInfoDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for DownloadInfoDialogPresentation {
    type Model = DownloadInfoDialogModel;
}
