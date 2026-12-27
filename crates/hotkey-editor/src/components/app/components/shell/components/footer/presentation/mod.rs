use crate::services::editor_state::context::use_editor_state;
use dioxus::prelude::ReadableExt;

pub(super) fn use_footer_scrolled_away() -> bool {
    *use_editor_state().footer_hidden().read()
}
