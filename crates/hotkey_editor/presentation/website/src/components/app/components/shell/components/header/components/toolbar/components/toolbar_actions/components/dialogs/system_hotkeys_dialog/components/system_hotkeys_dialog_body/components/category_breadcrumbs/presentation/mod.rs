use super::model::CategoryBreadcrumbsModel;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, Signal, WritableExt, use_signal};
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

pub(super) struct CategoryBreadcrumbsPresentation {
    pub(super) active_category: Signal<SystemHotkeyCategory>,
    pub(super) open_signal: Signal<bool>,
    pub(super) open_state: bool,
    pub(super) trigger_label: String,
    pub(super) toggle_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_category_breadcrumbs(
    props: &CategoryBreadcrumbsModel,
) -> CategoryBreadcrumbsPresentation {
    let active_category = props.active_category;
    let mut open_signal = use_signal::<bool>(|| false);
    let open_state = open_signal();
    let trigger_label = active_category.read().to_string();
    let toggle_handler = EventHandler::new(move |_event: MouseEvent| {
        let next_state = !*open_signal.read();
        open_signal.set(next_state);
    });
    CategoryBreadcrumbsPresentation {
        active_category,
        open_signal,
        open_state,
        trigger_label,
        toggle_handler,
    }
}
