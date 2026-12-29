use crate::services::custom_keys::context::use_custom_keys_service;
use dioxus::prelude::{ReadSignal, use_memo};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;

pub(super) struct PreviewTextareaHostPresentation {
    pub(super) text: ReadSignal<String>,
}

pub(super) fn use_preview_textarea_host() -> PreviewTextareaHostPresentation {
    let custom_keys_service = use_custom_keys_service();
    let text = use_memo(move || custom_keys_service.exported_text());
    let text = text.into();
    PreviewTextareaHostPresentation { text }
}

impl Layer for PreviewTextareaHostPresentation {
    type Layer = PresentationLayer;
}
