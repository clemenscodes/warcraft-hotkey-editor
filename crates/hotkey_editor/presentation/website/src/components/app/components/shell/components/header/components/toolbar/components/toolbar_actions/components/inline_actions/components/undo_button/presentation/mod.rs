use super::data::ACCESSIBLE_LABEL;
use crate::components::app::components::shell::components::icons::ICON_UNDO;
use crate::services::undo::context::use_undo_history;
use dioxus::prelude::{EventHandler, MouseEvent};

pub(super) struct UndoButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) accessible_label: &'static str,
    pub(super) lock_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_undo_button() -> UndoButtonPresentation {
    let history = use_undo_history();
    let has_undo_snapshot = history.has_undo_snapshot();
    let lock_state = !has_undo_snapshot;
    let click_handler = EventHandler::new(move |_event: MouseEvent| history.undo());
    UndoButtonPresentation {
        icon: ICON_UNDO,
        accessible_label: ACCESSIBLE_LABEL,
        lock_state,
        click_handler,
    }
}
