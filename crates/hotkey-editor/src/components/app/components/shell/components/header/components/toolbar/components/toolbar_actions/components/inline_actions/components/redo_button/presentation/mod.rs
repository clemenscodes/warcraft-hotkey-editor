use super::data::ARIA_LABEL;
use crate::components::app::components::shell::components::icons::ICON_REDO;
use crate::services::undo::context::use_undo_history;
use dioxus::prelude::{EventHandler, MouseEvent};

pub(super) struct RedoButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) aria_label: &'static str,
    pub(super) lock_state: bool,
    pub(super) onclick: EventHandler<MouseEvent>,
}

pub(super) fn use_redo_button() -> RedoButtonPresentation {
    let history = use_undo_history();
    let can_redo = history.can_redo();
    let lock_state = !can_redo;
    let onclick = EventHandler::new(move |_event: MouseEvent| history.redo());
    RedoButtonPresentation {
        icon: ICON_REDO,
        aria_label: ARIA_LABEL,
        lock_state,
        onclick,
    }
}
