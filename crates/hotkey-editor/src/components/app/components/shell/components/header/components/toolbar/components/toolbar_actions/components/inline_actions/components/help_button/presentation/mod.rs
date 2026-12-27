use super::data::ARIA_LABEL;
use crate::components::app::components::shell::components::dialog_toggle::use_dialog_toggle;
use crate::components::app::components::shell::components::icons::ICON_HELP;
use crate::persistence::onboarding_persistence::OnboardingPersistence;
use crate::services::viewport::use_is_pager_viewport;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, PointerEvent, use_signal};

pub(super) struct HelpButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) aria_label: &'static str,
    pub(super) aria_haspopup: Option<&'static str>,
    pub(super) expansion_state: Option<bool>,
    pub(super) open: bool,
    pub(super) onpointerdown: EventHandler<PointerEvent>,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) on_open_change: Callback<bool>,
}

pub(super) fn use_help_button() -> HelpButtonPresentation {
    let pager_viewport = use_is_pager_viewport();
    let open_signal =
        use_signal::<bool>(move || !pager_viewport && !OnboardingPersistence::has_been_seen());
    let open = open_signal();
    let toggle = use_dialog_toggle(open_signal);
    let onpointerdown = toggle.onpointerdown();
    let onclick = toggle.onclick();
    let on_open_change = toggle.on_open_change();
    let aria_haspopup = Some("dialog");
    let expansion_state = Some(open);
    HelpButtonPresentation {
        icon: ICON_HELP,
        aria_label: ARIA_LABEL,
        aria_haspopup,
        expansion_state,
        open,
        onpointerdown,
        onclick,
        on_open_change,
    }
}
