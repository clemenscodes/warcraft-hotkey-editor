use std::collections::BTreeMap;
use super::model::KeyCaptureModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::state::use_system_hotkeys_dialog_state;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use crate::services::custom_keys::context::use_custom_keys_service;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, WritableExt};
use hotkey_editor_application::key::KeyCode;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) struct KeyCapturePresentation {
    pub(super) conflict: bool,
    pub(super) label: String,
    pub(super) tooltip_text: String,
    pub(super) tooltip_position: TooltipPosition,
    pub(super) edit_state: bool,
    pub(super) title: String,
    pub(super) current_code: KeyCode,
    pub(super) conflicts: BTreeMap<KeyCode, Vec<String>>,
    pub(super) open_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) pick_handler: EventHandler<KeyCode>,
    pub(super) close_handler: EventHandler<()>,
}

pub(super) fn use_key_capture(props: &KeyCaptureModel) -> KeyCapturePresentation {
    let custom_keys_service = use_custom_keys_service();
    let dialog_state = use_system_hotkeys_dialog_state();
    let mut editing_section = dialog_state.editing_section();
    let lookup_identity = props.section_identity;

    let binding = custom_keys_service.slot_binding(lookup_identity);
    let conflict_state = !binding.colliding_names.is_empty();
    let conflict_title = if conflict_state {
        let name_text = binding.colliding_names.join(", ");
        format!("Also used by {name_text}")
    } else {
        String::new()
    };
    let edit_state = *editing_section.read() == Some(lookup_identity);
    let key_label = binding.label.to_string();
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
    let tooltip_position = TooltipPosition::TopSide;
    let title = String::from("Pick a hotkey");
    let open_state = true;
    KeyCapturePresentation {
        conflict: conflict_state,
        label: key_label,
        tooltip_text: conflict_title,
        tooltip_position,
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

impl Layer for KeyCapturePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for KeyCapturePresentation {
    type Model = KeyCaptureModel;
}
