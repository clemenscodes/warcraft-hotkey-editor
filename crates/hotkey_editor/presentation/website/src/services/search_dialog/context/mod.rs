use dioxus::prelude::{Callback, try_consume_context, use_context_provider};

use crate::services::search_dialog::SearchDialogDismiss;

pub(crate) fn use_search_dialog_dismiss() -> Option<SearchDialogDismiss> {
    try_consume_context::<SearchDialogDismiss>()
}

pub(crate) fn use_search_dialog_dismiss_provider(open_change_handler: Callback<bool>) {
    let search_dialog_dismiss = SearchDialogDismiss::from(open_change_handler);
    use_context_provider(|| search_dialog_dismiss);
}
