use dioxus::prelude::EventHandler;

use super::model::CurrentHotkeySlotModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct HotkeySlotKeyCell {
    pub(super) label: String,
    pub(super) edit_state: bool,
    pub(super) special_state: bool,
    pub(super) title: String,
    pub(super) activate_handler: EventHandler<()>,
}

pub(super) struct CurrentHotkeySlotDispatch {
    pub(super) key_cell: Option<HotkeySlotKeyCell>,
    pub(super) information_text: Option<String>,
}

impl From<&CurrentHotkeySlotModel> for CurrentHotkeySlotDispatch {
    fn from(props: &CurrentHotkeySlotModel) -> Self {
        if props.hotkey_field_visibility {
            let title = String::from("Hotkey");
            let key_cell = HotkeySlotKeyCell {
                label: props.hotkey_label.clone(),
                edit_state: props.hotkey_edit_state,
                special_state: props.token_specialty,
                title,
                activate_handler: props.hotkey_activate_handler,
            };
            return Self {
                key_cell: Some(key_cell),
                information_text: None,
            };
        }
        if props.research_field_visibility {
            let title = String::from("Research hotkey");
            let key_cell = HotkeySlotKeyCell {
                label: props.research_label.clone(),
                edit_state: props.research_edit_state,
                special_state: props.research_token_specialty,
                title,
                activate_handler: props.research_activate_handler,
            };
            return Self {
                key_cell: Some(key_cell),
                information_text: None,
            };
        }
        if props.information_state {
            let information_text = String::from("Passive racial ability");
            return Self {
                key_cell: None,
                information_text: Some(information_text),
            };
        }
        Self {
            key_cell: None,
            information_text: None,
        }
    }
}

impl Layer for CurrentHotkeySlotDispatch {
    type Layer = PresentationLayer;
}

impl Presentation for CurrentHotkeySlotDispatch {
    type Model = CurrentHotkeySlotModel;
}
