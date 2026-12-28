use dioxus::prelude::use_context;

use crate::services::undo::UndoHistory;

pub(crate) fn use_undo_history() -> UndoHistory {
    use_context()
}
