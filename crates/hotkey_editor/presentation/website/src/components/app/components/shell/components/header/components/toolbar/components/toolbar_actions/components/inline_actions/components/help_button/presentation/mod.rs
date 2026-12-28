use super::data::ACCESSIBLE_LABEL;
use crate::components::app::components::shell::components::dialog_toggle::use_dialog_toggle;
use crate::components::app::components::shell::components::icons::ICON_HELP;
use crate::services::viewport::use_pager_viewport;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, PointerEvent, use_signal};
use hotkey_editor_infrastructure_repository_local_storage::first_visit::FirstVisitPersistence;

pub(super) struct HelpButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) accessible_label: &'static str,
    pub(super) popup_kind: Option<&'static str>,
    pub(super) expansion_state: Option<bool>,
    pub(super) open_state: bool,
    pub(super) pointer_down_handler: EventHandler<PointerEvent>,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_help_button() -> HelpButtonPresentation {
    let pager_viewport = use_pager_viewport();
    let open_signal = use_signal::<bool>(move || {
        !pager_viewport && !FirstVisitPersistence::has_completion()
    });
    let open_state = open_signal();
    let toggle = use_dialog_toggle(open_signal);
    let pointer_down_handler = toggle.compose_press_handler();
    let click_handler = toggle.compose_click_handler();
    let open_change_handler = toggle.open_change_handler();
    let popup_kind = Some("dialog");
    let expansion_state = Some(open_state);
    HelpButtonPresentation {
        icon: ICON_HELP,
        accessible_label: ACCESSIBLE_LABEL,
        popup_kind,
        expansion_state,
        open_state,
        pointer_down_handler,
        click_handler,
        open_change_handler,
    }
}
