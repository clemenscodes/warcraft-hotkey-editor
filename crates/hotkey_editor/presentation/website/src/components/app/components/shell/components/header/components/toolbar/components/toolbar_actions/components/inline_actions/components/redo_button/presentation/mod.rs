use super::data::ACCESSIBLE_LABEL;
use crate::components::app::components::shell::components::icons::ICON_REDO;
use crate::services::undo::context::use_undo_history;
use dioxus::prelude::{EventHandler, MouseEvent};

pub(super) struct RedoButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) accessible_label: &'static str,
    pub(super) lock_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_redo_button() -> RedoButtonPresentation {
    let history = use_undo_history();
    let has_redo_snapshot = history.has_redo_snapshot();
    let lock_state = !has_redo_snapshot;
    let click_handler = EventHandler::new(move |_event: MouseEvent| history.redo());
    RedoButtonPresentation {
        icon: ICON_REDO,
        accessible_label: ACCESSIBLE_LABEL,
        lock_state,
        click_handler,
    }
}
