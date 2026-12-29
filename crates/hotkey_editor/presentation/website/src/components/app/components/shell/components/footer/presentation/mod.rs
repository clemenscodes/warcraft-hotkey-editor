use crate::services::editor::state::context::use_editor_state;
use dioxus::prelude::ReadableExt;

pub(super) fn use_footer_scroll_departure() -> bool {
    *use_editor_state().footer_concealment().read()
}
