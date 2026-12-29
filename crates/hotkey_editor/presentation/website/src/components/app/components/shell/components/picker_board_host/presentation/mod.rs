use super::model::PickerBoardHostModel;
use crate::components::app::components::shell::components::key_picker_board::BrowserKeyEvent;
use crate::services::browser_page::document;
use crate::services::rejection::report_rejection;
use dioxus::prelude::{WritableExt, use_drop, use_effect, use_hook, use_signal};
use hotkey_editor_application::key::KeyCode;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

pub(super) fn use_board_keyboard(props: &PickerBoardHostModel) {
    use_focus_gap_keyboard(props);
    use_tab_focus_ring();
}

fn use_tab_focus_ring() {
    let listener = use_hook(|| {
        let closure = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                if event.key() == "Tab" {
                    event.prevent_default();
                    event.stop_propagation();
                }
            },
        );
        let document = document();
        let target = closure.as_ref().unchecked_ref();
        report_rejection(
            document.add_event_listener_with_callback_and_bool("keydown", target, true),
        );
        Rc::new(closure)
    });
    use_drop(move || {
        let document = document();
        let listener_value: &wasm_bindgen::JsValue = listener.as_ref().as_ref();
        let target = listener_value.unchecked_ref();
        report_rejection(
            document.remove_event_listener_with_callback_and_bool("keydown", target, true),
        );
    });
}

#[derive(Clone, Copy, PartialEq)]
enum PendingKeyPress {
    Pick(KeyCode),
    Dismiss,
}

fn use_focus_gap_keyboard(props: &PickerBoardHostModel) {
    let mut candidates: Vec<KeyCode> = Vec::new();
    for column in &props.columns {
        let column_codes = column.pickable_codes();
        candidates.extend(column_codes);
    }
    let mut key_press = use_signal(|| Option::<PendingKeyPress>::None);
    let listener = use_hook(move || {
        let mut key_press = key_press;
        let candidates = candidates;
        let closure = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                let key = event.key();
                if key == "Escape" {
                    event.prevent_default();
                    event.stop_propagation();
                    key_press.set(Some(PendingKeyPress::Dismiss));
                    return;
                }
                let board_focus = document()
                    .active_element()
                    .map(|activity| activity.matches(".key-picker-board").unwrap_or(false))
                    .unwrap_or(false);
                if board_focus {
                    return;
                }
                let code = event.code();
                let browser_event = BrowserKeyEvent::from((key.as_str(), code.as_str()));
                let Some(key) = browser_event.resolve_candidate(&candidates) else {
                    return;
                };
                event.prevent_default();
                key_press.set(Some(PendingKeyPress::Pick(key)));
            },
        );
        let document = document();
        let target = closure.as_ref().unchecked_ref();
        report_rejection(
            document.add_event_listener_with_callback_and_bool("keydown", target, true),
        );
        Rc::new(closure)
    });
    let pick_handler = props.pick_handler;
    let close_handler = props.close_handler;
    use_effect(move || {
        let Some(press) = key_press() else {
            return;
        };
        key_press.set(None);
        match press {
            PendingKeyPress::Pick(code) => pick_handler.call(code),
            PendingKeyPress::Dismiss => close_handler.call(()),
        }
    });
    use_drop(move || {
        let document = document();
        let listener_value: &wasm_bindgen::JsValue = listener.as_ref().as_ref();
        let target = listener_value.unchecked_ref();
        report_rejection(
            document.remove_event_listener_with_callback_and_bool("keydown", target, true),
        );
    });
}
