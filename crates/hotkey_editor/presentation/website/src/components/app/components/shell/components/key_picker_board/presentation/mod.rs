use super::cell::KeyColumn;
use super::key_event::BrowserKeyEvent;
use super::model::KeyPickerBoardModel;
use dioxus::prelude::{Event, EventHandler, KeyboardData};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::key::KeyCode;

pub(super) struct KeyPickerBoardPresentation {
    pub(super) columns: Vec<KeyColumn>,
    pub(super) pick_handler: EventHandler<KeyCode>,
    pub(super) key_press_handler: EventHandler<Event<KeyboardData>>,
}

impl From<&KeyPickerBoardModel> for KeyPickerBoardPresentation {
    fn from(props: &KeyPickerBoardModel) -> Self {
        let pick_handler = props.pick_handler;
        let columns = props.columns.clone();
        let mut pickable_codes: Vec<KeyCode> = Vec::new();
        for column in &columns {
            let column_codes = column.pickable_codes();
            pickable_codes.extend(column_codes);
        }
        let key_press_handler = EventHandler::new(move |event: Event<KeyboardData>| {
            event.stop_propagation();
            let key_value = event.data().key().to_string();
            let code_value = event.data().code().to_string();
            let browser_event = BrowserKeyEvent::from((key_value.as_str(), code_value.as_str()));
            let Some(icon) = browser_event.resolve_candidate(&pickable_codes) else {
                return;
            };
            event.prevent_default();
            pick_handler.call(icon);
        });
        Self {
            columns,
            pick_handler,
            key_press_handler,
        }
    }
}

impl Layer for KeyPickerBoardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for KeyPickerBoardPresentation {
    type Model = KeyPickerBoardModel;
}
