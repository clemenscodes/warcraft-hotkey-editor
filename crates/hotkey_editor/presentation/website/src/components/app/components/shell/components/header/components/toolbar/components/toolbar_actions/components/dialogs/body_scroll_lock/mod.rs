use crate::services::browser_page::resolve_root_element;
use crate::services::rejection::report_rejection;
use dioxus::prelude::{use_drop, use_effect};
use std::cell::Cell;

thread_local! {
    static OPEN_DIALOG_COUNT: Cell<i32> = const {Cell::new(0)};
}

fn update_open_dialog_count(change: i32) {
    let next_count = OPEN_DIALOG_COUNT.with(|open_dialog_count| {
        open_dialog_count.set(open_dialog_count.get() + change);
        open_dialog_count.get()
    });
    let lock_state = next_count > 0;
    let overflow = lock_state.then_some("hidden").unwrap_or_default();
    let overscroll_behavior = lock_state.then_some("contain").unwrap_or_default();
    let style = resolve_root_element().style();
    report_rejection(style.set_property("overflow", overflow));
    report_rejection(style.set_property("overscroll-behavior", overscroll_behavior));
}

pub(crate) fn use_body_scroll_lock() {
    use_effect(|| update_open_dialog_count(1));
    use_drop(|| update_open_dialog_count(-1));
}
