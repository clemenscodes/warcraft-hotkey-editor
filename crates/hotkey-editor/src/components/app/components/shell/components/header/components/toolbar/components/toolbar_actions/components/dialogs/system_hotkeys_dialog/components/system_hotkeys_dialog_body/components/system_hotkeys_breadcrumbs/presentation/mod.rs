use super::model::SystemHotkeysBreadcrumbsModel;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, Signal, WritableExt, use_signal};
use warcraft_api::SystemHotkeysCategory;

pub(super) struct SystemHotkeysBreadcrumbsPresentation {
    pub(super) active_category: Signal<SystemHotkeysCategory>,
    pub(super) open: Signal<bool>,
    pub(super) is_open: bool,
    pub(super) trigger_label: String,
    pub(super) on_toggle: EventHandler<MouseEvent>,
}

pub(super) fn use_system_hotkeys_breadcrumbs(
    props: &SystemHotkeysBreadcrumbsModel,
) -> SystemHotkeysBreadcrumbsPresentation {
    let active_category = props.active_category;
    let mut open = use_signal::<bool>(|| false);
    let is_open = open();
    let trigger_label = active_category.read().to_string();
    let on_toggle = EventHandler::new(move |_event: MouseEvent| {
        let next = !*open.read();
        open.set(next);
    });
    SystemHotkeysBreadcrumbsPresentation {
        active_category,
        open,
        is_open,
        trigger_label,
        on_toggle,
    }
}
