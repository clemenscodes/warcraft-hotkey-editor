use super::data::ACCESSIBLE_LABEL;
use crate::components::app::components::shell::components::icons::ICON_DOWNLOAD;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, WritableExt, use_signal};

pub(super) struct ExportButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) accessible_label: &'static str,
    pub(super) open_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_export_button() -> ExportButtonPresentation {
    let mut open_signal = use_signal::<bool>(|| false);
    let open_state = open_signal();
    let click_handler = EventHandler::new(move |_event: MouseEvent| open_signal.set(true));
    let open_change_handler = Callback::new(move |open_state: bool| open_signal.set(open_state));
    ExportButtonPresentation {
        icon: ICON_DOWNLOAD,
        accessible_label: ACCESSIBLE_LABEL,
        open_state,
        click_handler,
        open_change_handler,
    }
}
