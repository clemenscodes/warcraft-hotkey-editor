use super::model::PickerBoardHostModel;
use crate::components::app::components::shell::components::key_picker_board::BrowserKeyEvent;
use dioxus::prelude::{WritableExt, use_drop, use_effect, use_hook, use_signal};
use std::rc::Rc;
use warcraft_core_key::KeyCode;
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
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            let target = closure.as_ref().unchecked_ref();
            let _ = document.add_event_listener_with_callback_and_bool("keydown", target, true);
        }
        Rc::new(closure)
    });
    use_drop(move || {
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            let js_value: &wasm_bindgen::JsValue = listener.as_ref().as_ref();
            let target = js_value.unchecked_ref();
            let _ = document.remove_event_listener_with_callback_and_bool("keydown", target, true);
        }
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
                let active_is_board = web_sys::window()
                    .and_then(|window| window.document())
                    .and_then(|document| document.active_element())
                    .map(|active| active.matches(".key-picker-board").unwrap_or(false))
                    .unwrap_or(false);
                if active_is_board {
                    return;
                }
                let key = event.key();
                if key == "Escape" {
                    event.prevent_default();
                    key_press.set(Some(PendingKeyPress::Dismiss));
                    return;
                }
                let code = event.code();
                let browser_event = BrowserKeyEvent::from((key.as_str(), code.as_str()));
                let Some(key) = browser_event.pick_among(&candidates) else {
                    return;
                };
                event.prevent_default();
                key_press.set(Some(PendingKeyPress::Pick(key)));
            },
        );
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            let target = closure.as_ref().unchecked_ref();
            let _ = document.add_event_listener_with_callback("keydown", target);
        }
        Rc::new(closure)
    });
    let on_pick = props.on_pick;
    let on_close = props.on_close;
    use_effect(move || {
        let Some(press) = key_press() else {
            return;
        };
        key_press.set(None);
        match press {
            PendingKeyPress::Pick(code) => on_pick.call(code),
            PendingKeyPress::Dismiss => on_close.call(()),
        }
    });
    use_drop(move || {
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            let js_value: &wasm_bindgen::JsValue = listener.as_ref().as_ref();
            let target = js_value.unchecked_ref();
            let _ = document.remove_event_listener_with_callback("keydown", target);
        }
    });
}
