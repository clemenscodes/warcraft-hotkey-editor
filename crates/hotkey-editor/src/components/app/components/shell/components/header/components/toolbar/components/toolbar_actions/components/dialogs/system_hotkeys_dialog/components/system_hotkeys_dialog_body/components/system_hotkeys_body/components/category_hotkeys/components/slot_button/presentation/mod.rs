use super::model::SlotButtonModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::system_slot::SystemSlotState;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::state::use_system_hotkeys_dialog_state;
use crate::components::app::components::shell::components::tooltip::TooltipPlacement;
use crate::services::customkeys::context::use_custom_keys_service;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, WritableExt, use_memo};
use std::collections::HashMap;
use warcraft_keybinds::KeyCode;
use domain_driven_design_core::presentation::Presentation;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

pub(super) struct SlotButtonPresentation {
    pub(super) state: SystemSlotState,
    pub(super) slot_label: String,
    pub(super) key_label: String,
    pub(super) tooltip_text: String,
    pub(super) tooltip_placement: TooltipPlacement,
    pub(super) conflict: bool,
    pub(super) drag_state: bool,
    pub(super) edit_state: bool,
    pub(super) title: String,
    pub(super) current_code: KeyCode,
    pub(super) conflicts: HashMap<KeyCode, Vec<String>>,
    pub(super) open: bool,
    pub(super) on_click: EventHandler<MouseEvent>,
    pub(super) on_pick: EventHandler<KeyCode>,
    pub(super) on_close: EventHandler<()>,
}

pub(super) fn use_slot_button(props: &SlotButtonModel) -> SlotButtonPresentation {
    let custom_keys_service = use_custom_keys_service();
    let dialog_state = use_system_hotkeys_dialog_state();
    let mut editing_section = dialog_state.editing_section();
    let lookup_id = props.section_id;
    let slot_label = props.slot_label.clone();

    let memoized_binding = use_memo(move || custom_keys_service.slot_binding(lookup_id));
    let binding = memoized_binding.read();
    let is_conflict = binding.is_conflict();
    let conflict_title = if is_conflict {
        let joined_names = binding.colliding_names().join(", ");
        format!("Also used by {joined_names}")
    } else {
        String::new()
    };
    let edit_state = *editing_section.read() == Some(lookup_id);
    let key_label = if edit_state {
        String::from("\u{2026}")
    } else {
        binding.effective_label().to_string()
    };
    let state = if edit_state {
        SystemSlotState::Highlighted
    } else if is_conflict {
        SystemSlotState::Conflict
    } else {
        SystemSlotState::Idle
    };
    let current_code = binding.current_code();
    let picker_conflicts = binding.picker_conflicts().clone();

    let on_click =
        EventHandler::new(move |_event: MouseEvent| editing_section.set(Some(lookup_id)));
    let on_pick = EventHandler::new(move |code: KeyCode| {
        custom_keys_service.set_system_hotkey(lookup_id, code);
        editing_section.set(None);
    });
    let on_close = EventHandler::new(move |_event: ()| editing_section.set(None));
    let tooltip_placement = TooltipPlacement::Below;
    let drag_state = false;
    let title = String::from("Pick a hotkey");
    let open = true;
    SlotButtonPresentation {
        state,
        slot_label,
        key_label,
        tooltip_text: conflict_title,
        tooltip_placement,
        conflict: is_conflict,
        drag_state,
        edit_state,
        title,
        current_code,
        conflicts: picker_conflicts,
        open,
        on_click,
        on_pick,
        on_close,
    }
}

impl Layer for SlotButtonPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for SlotButtonPresentation {
    type Model = SlotButtonModel;
}
