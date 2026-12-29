use super::data::ACCESSIBLE_LABEL;
use crate::components::app::components::shell::components::icons::ICON_UPLOAD;
use crate::services::announcer::context::use_announcer;
use crate::services::custom_keys::context::use_custom_keys_service;
use crate::services::rejection::report_rejection;
use dioxus::prelude::{
    Callback, EventHandler, FormEvent, MouseEvent, WritableExt, spawn, use_signal,
};
use domain_driven_design_application::command::SynchronousCommandHandler;
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;

pub(super) fn use_upload_file_import() -> EventHandler<FormEvent> {
    let custom_keys_service = use_custom_keys_service();
    let announcer = use_announcer();
    EventHandler::new(move |event: FormEvent| {
        let files = event.files();
        let Some(first_file) = files.into_iter().next() else {
            let title = String::from("No file selected");
            let announcement = Announcement::from((Status::Error, title));
            announcer.dispatch_command(announcement);
            return;
        };
        spawn(async move {
            match first_file.read_string().await {
                Ok(contents) => {
                    let outcome = custom_keys_service.adopt_overlay(contents.as_str());
                    let binding_count = outcome.ability_count;
                    let command_count = outcome.command_count;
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
                    report_rejection::<(), _>(Err(error));
                    let description = String::from("The browser cannot read the file");
                    let title = String::from("Import failed");
                    let announcement = Announcement::from((
                        Status::Error,
                        title,
                        Some(description),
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
    pub(super) accessible_label: &'static str,
    pub(super) open_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) open_change_handler: Callback<bool>,
    pub(super) change_handler: EventHandler<FormEvent>,
}

pub(super) fn use_upload_button() -> UploadButtonPresentation {
    let change_handler = use_upload_file_import();
    let mut open_signal = use_signal::<bool>(|| false);
    let open_state = open_signal();
    let click_handler = EventHandler::new(move |_event: MouseEvent| open_signal.set(true));
    let open_change_handler = Callback::new(move |open_state: bool| open_signal.set(open_state));
    UploadButtonPresentation {
        icon: ICON_UPLOAD,
        accessible_label: ACCESSIBLE_LABEL,
        open_state,
        click_handler,
        open_change_handler,
        change_handler,
    }
}
