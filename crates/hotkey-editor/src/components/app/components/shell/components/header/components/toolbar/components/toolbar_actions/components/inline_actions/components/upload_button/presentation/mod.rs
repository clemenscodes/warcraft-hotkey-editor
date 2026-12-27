use super::data::ARIA_LABEL;
use crate::components::app::components::shell::components::icons::ICON_UPLOAD;
use crate::services::announcer::context::use_announcer;
use crate::services::customkeys::context::{use_custom_keys_service, use_upload_status};
use crate::services::customkeys::upload_status::UploadStatus;
use dioxus::prelude::{
    Callback, EventHandler, FormEvent, MouseEvent, WritableExt, spawn, use_signal,
};
use domain_driven_design_core::command::SynchronousCommandHandler;
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;

pub(super) fn use_upload_file_import() -> EventHandler<FormEvent> {
    let custom_keys_service = use_custom_keys_service();
    let mut upload_status = use_upload_status();
    let announcer = use_announcer();
    EventHandler::new(move |event: FormEvent| {
        let files = event.files();
        let Some(first_file) = files.into_iter().next() else {
            upload_status.set(UploadStatus::Error("No file selected".into()));
            let title = String::from("No file selected");
            let announcement = Announcement::from((Status::Error, title));
            announcer.dispatch_command(announcement);
            return;
        };
        upload_status.set(UploadStatus::Loading);
        spawn(async move {
            match first_file.read_string().await {
                Ok(contents) => {
                    let outcome = custom_keys_service.import_overlay(contents.as_str());
                    let binding_count = outcome.binding_count();
                    let command_count = outcome.command_count();
                    let loaded_status = UploadStatus::Loaded {
                        binding_count,
                        command_count,
                    };
                    upload_status.set(loaded_status);
                    let description = format!(
                        "{binding_count} ability bindings, {command_count} command bindings imported",
                    );
                    let title = String::from("CustomKeys.txt imported");
                    let announcement = Announcement::from((
                        Status::Success,
                        title,
                        Some(description),
                        Lifetime::default(),
                    ));
                    announcer.dispatch_command(announcement);
                }
                Err(error) => {
                    let message = format!("{error}");
                    upload_status.set(UploadStatus::Error(message.clone()));
                    let title = String::from("Import failed");
                    let announcement = Announcement::from((
                        Status::Error,
                        title,
                        Some(message),
                        Lifetime::default(),
                    ));
                    announcer.dispatch_command(announcement);
                }
            }
        });
    })
}

pub(super) struct UploadButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) aria_label: &'static str,
    pub(super) open: bool,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) on_open_change: Callback<bool>,
    pub(super) on_change: EventHandler<FormEvent>,
}

pub(super) fn use_upload_button() -> UploadButtonPresentation {
    let on_change = use_upload_file_import();
    let mut open_signal = use_signal::<bool>(|| false);
    let open = open_signal();
    let onclick = EventHandler::new(move |_event: MouseEvent| open_signal.set(true));
    let on_open_change = Callback::new(move |is_open: bool| open_signal.set(is_open));
    UploadButtonPresentation {
        icon: ICON_UPLOAD,
        aria_label: ARIA_LABEL,
        open,
        onclick,
        on_open_change,
        on_change,
    }
}
