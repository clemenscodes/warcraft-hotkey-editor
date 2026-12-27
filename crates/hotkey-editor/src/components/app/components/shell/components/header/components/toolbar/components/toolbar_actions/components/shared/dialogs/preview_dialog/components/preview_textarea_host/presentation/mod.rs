use super::model::PreviewTextareaHostModel;
use crate::services::customkeys::context::use_custom_keys_service;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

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

impl Presentation for PreviewTextareaHostPresentation {
    type Model = PreviewTextareaHostModel;
}
