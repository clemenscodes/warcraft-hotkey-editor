use dioxus::prelude::{Callback, try_consume_context, use_context_provider};

use crate::services::search_dialog::SearchDialogDismiss;

pub(crate) fn use_search_dialog_dismiss() -> Option<SearchDialogDismiss> {
    try_consume_context::<SearchDialogDismiss>()
}

pub(crate) fn use_search_dialog_dismiss_provider(on_open_change: Callback<bool>) {
    let search_dialog_dismiss = SearchDialogDismiss::from(on_open_change);
    use_context_provider(|| search_dialog_dismiss);
}
