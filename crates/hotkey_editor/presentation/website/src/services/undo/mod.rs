use crate::services::browser_page::document;
use crate::services::browser_page::window;
use crate::services::rejection::report_rejection;
pub mod context;

use dioxus::prelude::{ReadableExt, Signal, WritableExt, use_hook, use_signal};
use domain_driven_design_core::command::Command;
use domain_driven_design_core::dispatch::Dispatch;
use domain_driven_design_core::service::SynchronousService;
use hotkey_editor_application::aggregate_service::AggregateService;
use hotkey_editor_application::editor_history::redo::Redo;
use hotkey_editor_application::editor_history::snapshot_record::SnapshotRecord;
use hotkey_editor_application::editor_history::undo::Undo;
use hotkey_editor_application::game_reference::GameReference;
use hotkey_editor_infrastructure_repository_local_storage::editor_history::EditorHistoryRepository;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_editor_history::EditorHistory;
use keybind_core_editor_history::identity::EditorHistoryIdentity;
use keybind_core_editor_history::snapshot::EditorSnapshot;
use keybind_core_layout::GridLayout;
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
    keys: Signal<CustomKeys>,
    game_reference: Signal<GameReference>,
    grid_layout: Signal<GridLayout>,
    history: Signal<EditorHistory>,
    aggregate_service: AggregateService<EditorHistoryRepository>,
    keyboard_request: Signal<Option<KeyboardUndoRequest>>,
}

impl UndoHistory {
    pub fn use_history(
        keys: Signal<CustomKeys>,
        game_reference: Signal<GameReference>,
        grid_layout: Signal<GridLayout>,
    ) -> Self {
        let start_snapshot = compose_snapshot(&keys, &game_reference, &grid_layout);
        let stored_history = EditorHistoryRepository::stored_history();
        let stored_history = stored_history.unwrap_or_default();
        let loaded_history = stored_history.replace_present_snapshot(start_snapshot);
        let history = use_signal(|| loaded_history);
        let persist_generation = use_signal::<u32>(|| 0);
        let repository = EditorHistoryRepository::from((history, persist_generation));
        let aggregate_service = AggregateService::from(repository);
        let keyboard_request = use_signal(|| None);
        Self {
            keys,
            game_reference,
            grid_layout,
            history,
            aggregate_service,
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
        self.history.read().maybe_undo_snapshot().is_some()
    }

    pub(crate) fn has_redo_snapshot(&self) -> bool {
        self.history.read().maybe_redo_snapshot().is_some()
    }

    fn dispatch<CommandType>(&self, command: CommandType) -> CommandType::Outcome
    where
        CommandType: Command<EditorHistory> + Send + 'static,
        CommandType::Outcome: Default + Send + 'static,
    {
        let identity = EditorHistoryIdentity;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_outcome = self.aggregate_service.try_dispatch_command(dispatch);
        dispatch_outcome.unwrap_or_default()
    }

    pub(crate) fn record(&self, current_value: EditorSnapshot) {
        let command = SnapshotRecord::from(current_value);
        self.dispatch(command);
    }

    pub(crate) fn undo(&self) {
        let command = Undo;
        let snapshot = self.dispatch(command);
        if let Some(snapshot) = snapshot {
            self.restore_snapshot(&snapshot);
        }
    }

    pub(crate) fn redo(&self) {
        let command = Redo;
        let snapshot = self.dispatch(command);
        if let Some(snapshot) = snapshot {
            self.restore_snapshot(&snapshot);
        }
    }

    fn restore_snapshot(&self, snapshot: &EditorSnapshot) {
        let mut keys = self.keys;
        let mut grid_layout = self.grid_layout;
        let restored_keys = self.game_reference.peek().parse_keys(snapshot.keys_text());
        keys.set(restored_keys);
        let restored_layout = snapshot.layout_text().parse::<GridLayout>();
        grid_layout.set(restored_layout.expect("a snapshot has the text of a layout"));
    }
}

fn compose_snapshot(
    keys: &Signal<CustomKeys>,
    game_reference: &Signal<GameReference>,
    grid_layout: &Signal<GridLayout>,
) -> EditorSnapshot {
    let keys_text = game_reference
        .peek()
        .normalize_keys(keys.peek().clone())
        .to_string();
    let grid_layout_text = grid_layout.peek().to_string();
    EditorSnapshot::from((keys_text, grid_layout_text))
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
