use crate::services::viewport::use_pager_viewport;
use dioxus::prelude::{Callback, WritableExt, use_signal};
use hotkey_editor_infrastructure_repository_local_storage::first_visit::FirstVisitPersistence;

pub(super) struct FirstVisitHintPresentation {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_first_visit_hint() -> FirstVisitHintPresentation {
    let pager_viewport = use_pager_viewport();
    let mut open_signal = use_signal::<bool>(move || {
        pager_viewport && !FirstVisitPersistence::has_completion()
    });
    let open_state = open_signal();
    let open_change_handler = Callback::new(move |open_state: bool| open_signal.set(open_state));
    FirstVisitHintPresentation {
        open_state,
        open_change_handler,
    }
}
