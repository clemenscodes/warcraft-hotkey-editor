use crate::services::browser_page::document;
use crate::services::browser_page::window;
use crate::services::rejection::report_rejection;
pub mod context;

use crate::services::custom_keys::service::CustomKeysService;
use dioxus::prelude::{ReadableExt, Signal, WritableExt, use_hook, use_signal};
use domain_driven_design_application::command::SynchronousCommandHandler;
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::editor_history::service::Redo;
use hotkey_editor_application::editor_history::service::SnapshotRecord;
use hotkey_editor_application::editor_history::service::Undo;
use hotkey_editor_application::editor_history::{EditorHistory, EditorSnapshot, HistoryService};
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_infrastructure_repository_local_storage::editor_history::EditorHistoryRepository;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum UndoDirection {
    Undo,
    Redo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct KeyboardUndoRequest {
    generation: u32,
    direction: UndoDirection,
}

#[derive(Clone, Copy)]
pub struct UndoHistory {
    keys: Signal<KeysText>,
    custom_keys_service: CustomKeysService,
    grid_layout: Signal<GridLayout>,
    history: Signal<EditorHistory>,
    history_service: HistoryService<EditorHistoryRepository>,
    keyboard_request: Signal<Option<KeyboardUndoRequest>>,
}

impl UndoHistory {
    pub fn use_history(
        keys: Signal<KeysText>,
        custom_keys_service: CustomKeysService,
        grid_layout: Signal<GridLayout>,
    ) -> Self {
        let start_snapshot = compose_snapshot(keys, custom_keys_service, grid_layout);
        let stored_history = EditorHistoryRepository::stored_history();
        let stored_history = stored_history.unwrap_or_default();
        let loaded_history = stored_history.replace_present_snapshot(start_snapshot);
        let history = use_signal(|| loaded_history);
        let persist_generation = use_signal::<u32>(|| 0);
        let repository = EditorHistoryRepository::from((history, persist_generation));
        let history_service = HistoryService::from(repository);
        let keyboard_request = use_signal(|| None);
        Self {
            keys,
            custom_keys_service,
            grid_layout,
            history,
            history_service,
            keyboard_request,
        }
    }

    pub(crate) fn respond_keyboard_request(&self) {
        let Some(request) = *self.keyboard_request.read() else {
            return;
        };
        match request.direction {
            UndoDirection::Undo => self.undo(),
            UndoDirection::Redo => self.redo(),
        }
    }

    pub(crate) fn has_undo_snapshot(&self) -> bool {
        self.history.read().has_undo_snapshot()
    }

    pub(crate) fn has_redo_snapshot(&self) -> bool {
        self.history.read().has_redo_snapshot()
    }

    pub(crate) fn record(&self, snapshot: EditorSnapshot) {
        let snapshot_record = SnapshotRecord { snapshot };
        let Ok(()) = self.history_service.dispatch_command(snapshot_record);
    }

    pub(crate) fn undo(&self) {
        let Ok(snapshot) = self.history_service.dispatch_command(Undo);
        if let Some(snapshot) = snapshot {
            self.restore_snapshot(snapshot);
        }
    }

    pub(crate) fn redo(&self) {
        let Ok(snapshot) = self.history_service.dispatch_command(Redo);
        if let Some(snapshot) = snapshot {
            self.restore_snapshot(snapshot);
        }
    }

    fn restore_snapshot(&self, snapshot: EditorSnapshot) {
        let mut keys = self.keys;
        let mut grid_layout = self.grid_layout;
        let service = self.custom_keys_service;
        keys.set(service.resolve_normal_form(snapshot.keys_text));
        grid_layout.set(snapshot.grid_layout);
    }
}

fn compose_snapshot(
    keys: Signal<KeysText>,
    custom_keys_service: CustomKeysService,
    grid_layout: Signal<GridLayout>,
) -> EditorSnapshot {
    let keys_text = custom_keys_service.resolve_normal_form(keys.peek().clone());
    let grid_layout = *grid_layout.peek();
    EditorSnapshot {
        keys_text,
        grid_layout,
    }
}

struct KeyListener {
    window: web_sys::Window,
    key_closure: Closure<dyn FnMut(web_sys::KeyboardEvent)>,
}

impl Drop for KeyListener {
    fn drop(&mut self) {
        let callback = self.key_closure.as_ref().unchecked_ref();
        report_rejection(
            self.window
                .remove_event_listener_with_callback("keydown", callback),
        );
    }
}

impl UndoHistory {
    pub(crate) fn use_keyboard_shortcuts(self) {
        use_hook(|| {
            let window = window();
            let key_closure = self.compose_key_closure();
            let callback = key_closure.as_ref().unchecked_ref();
            report_rejection(window.add_event_listener_with_callback("keydown", callback));
            let listener = KeyListener {
                window,
                key_closure,
            };
            Some(Rc::new(listener))
        });
    }

    fn compose_key_closure(self) -> Closure<dyn FnMut(web_sys::KeyboardEvent)> {
        let request_generation: Rc<Cell<u32>> = Rc::new(Cell::new(0));
        let mut keyboard_request = self.keyboard_request;
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            let key = event.key();
            let undo_key_state = key.eq_ignore_ascii_case("z");
            let redo_key_state = key.eq_ignore_ascii_case("y");
            if !undo_key_state && !redo_key_state {
                return;
            }
            if !(event.ctrl_key() || event.meta_key()) {
                return;
            }
            if has_editable_focus() {
                return;
            }
            event.prevent_default();
            let redo_request = redo_key_state || (undo_key_state && event.shift_key());
            let direction = if redo_request {
                UndoDirection::Redo
            } else {
                UndoDirection::Undo
            };
            let next_generation = request_generation.get().wrapping_add(1);
            request_generation.set(next_generation);
            let request = KeyboardUndoRequest {
                generation: next_generation,
                direction,
            };
            keyboard_request.set(Some(request));
        })
    }
}

fn has_editable_focus() -> bool {
    document().active_element().is_some_and(|active_element| {
        let tag_name = active_element.tag_name().to_ascii_lowercase();
        let element: &web_sys::HtmlElement = active_element.unchecked_ref();
        ["input", "textarea", "select"].contains(&tag_name.as_str())
            || element.is_content_editable()
    })
}
