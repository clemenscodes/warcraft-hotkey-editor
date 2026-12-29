use super::model::SlotButtonModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::hotkey_slot::SystemSlotState;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::state::use_system_hotkeys_dialog_state;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use crate::services::custom_keys::context::use_custom_keys_service;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, WritableExt, use_memo};
use std::collections::BTreeMap;
use hotkey_editor_application::key::KeyCode;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) struct SlotButtonPresentation {
    pub(super) state: SystemSlotState,
    pub(super) slot_label: String,
    pub(super) key_label: String,
    pub(super) tooltip_text: String,
    pub(super) tooltip_position: TooltipPosition,
    pub(super) conflict: bool,
    pub(super) drag_state: bool,
    pub(super) edit_state: bool,
    pub(super) title: String,
    pub(super) current_code: KeyCode,
    pub(super) conflicts: BTreeMap<KeyCode, Vec<String>>,
    pub(super) open_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) pick_handler: EventHandler<KeyCode>,
    pub(super) close_handler: EventHandler<()>,
}

pub(super) fn use_slot_button(props: &SlotButtonModel) -> SlotButtonPresentation {
    let custom_keys_service = use_custom_keys_service();
    let dialog_state = use_system_hotkeys_dialog_state();
    let mut editing_section = dialog_state.editing_section();
    let lookup_identity = props.section_identity;
    let slot_label = props.slot_label.clone();

    let binding_memo = use_memo(move || custom_keys_service.slot_binding(lookup_identity));
    let binding = binding_memo.read();
    let conflict_state = !binding.colliding_names.is_empty();
    let conflict_title = if conflict_state {
        let name_text = binding.colliding_names.join(", ");
        format!("Also used by {name_text}")
    } else {
        String::new()
    };
    let edit_state = *editing_section.read() == Some(lookup_identity);
    let key_label = if edit_state {
        String::from("\u{2026}")
    } else {
        binding.label.to_string()
    };
    let state = if edit_state {
        SystemSlotState::HighlightState
    } else if conflict_state {
        SystemSlotState::Conflict
    } else {
        SystemSlotState::Idleness
    };
    let current_code = binding.key_code;
    let picker_conflicts = binding.key_conflicts.clone();

    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        editing_section.set(Some(lookup_identity))
    });
    let pick_handler = EventHandler::new(move |code: KeyCode| {
        custom_keys_service.set_system_hotkey(lookup_identity, code);
        editing_section.set(None);
    });
    let close_handler = EventHandler::new(move |_event: ()| editing_section.set(None));
    let tooltip_position = TooltipPosition::BottomSide;
    let drag_state = false;
    let title = String::from("Pick a hotkey");
    let open_state = true;
    SlotButtonPresentation {
        state,
        slot_label,
        key_label,
        tooltip_text: conflict_title,
        tooltip_position,
        conflict: conflict_state,
        drag_state,
        edit_state,
        title,
        current_code,
        conflicts: picker_conflicts,
        open_state,
        click_handler,
        pick_handler,
        close_handler,
    }
}

impl Layer for SlotButtonPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for SlotButtonPresentation {
    type Model = SlotButtonModel;
}
