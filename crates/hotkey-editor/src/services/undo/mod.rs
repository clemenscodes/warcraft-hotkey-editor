pub mod context;

use crate::repository::editor_history_repository::EditorHistoryRepository;
use dioxus::prelude::{ReadableExt, Signal, WritableExt, use_signal};
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::dispatch::Dispatch;
use domain_driven_design_core::layer::ApplicationLayer;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::service::SynchronousService;
use hotkey_editor_application::editor_history::redo::Redo;
use hotkey_editor_application::editor_history::snapshot_record::SnapshotRecord;
use hotkey_editor_application::editor_history::undo::Undo;
use hotkey_editor_application::game_reference::GameReference;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_editor_history::EditorHistory;
use keybind_core_editor_history::identity::EditorHistoryIdentity;
use keybind_core_editor_history::snapshot::EditorSnapshot;
use keybind_core_layout::GridLayout;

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
    keys: Signal<Option<CustomKeys>>,
    game_reference: Signal<GameReference>,
    grid_layout: Signal<GridLayout>,
    history: Signal<EditorHistory>,
    repository: EditorHistoryRepository,
    keyboard_request: Signal<Option<KeyboardUndoRequest>>,
    handled_request_generation: Signal<u32>,
}

impl UndoHistory {
    pub fn use_history(
        keys: Signal<Option<CustomKeys>>,
        game_reference: Signal<GameReference>,
        grid_layout: Signal<GridLayout>,
    ) -> Self {
        let boot_present = snapshot_from_state(&keys, &game_reference, &grid_layout);
        let stored_history = EditorHistoryRepository::stored_history();
        let stored_history = stored_history.unwrap_or_default();
        let loaded_history = stored_history.replace_present_snapshot(boot_present);
        let history = use_signal(|| loaded_history);
        let persist_generation = use_signal::<u32>(|| 0);
        let repository = EditorHistoryRepository::from((history, persist_generation));
        let keyboard_request = use_signal(|| None);
        let handled_request_generation = use_signal::<u32>(|| 0);
        Self {
            keys,
            game_reference,
            grid_layout,
            history,
            repository,
            keyboard_request,
            handled_request_generation,
        }
    }

    pub(crate) fn edit_history_by_key(&self) {
        let Some(request) = *self.keyboard_request.read() else {
            return;
        };
        if request.generation == *self.handled_request_generation.peek() {
            return;
        }
        let mut handled_request_generation = self.handled_request_generation;
        handled_request_generation.set(request.generation);
        match request.direction {
            UndoDirection::Undo => self.undo(),
            UndoDirection::Redo => self.redo(),
        }
    }

    pub(crate) fn can_undo(&self) -> bool {
        self.history.read().maybe_undo_snapshot().is_some()
    }

    pub(crate) fn can_redo(&self) -> bool {
        self.history.read().maybe_redo_snapshot().is_some()
    }

    fn dispatch<CommandType>(&self, command: CommandType) -> CommandType::Outcome
    where
        CommandType: Command<EditorHistory> + Send + 'static,
        CommandType::Outcome: Default + Send + 'static,
    {
        let identity = EditorHistoryIdentity;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_outcome = self.try_dispatch_command(dispatch);
        dispatch_outcome.unwrap_or_default()
    }

    pub(crate) fn record(&self, current: EditorSnapshot) {
        let command = SnapshotRecord::from(current);
        self.dispatch(command);
    }

    pub(crate) fn undo(&self) {
        let command = Undo;
        let snapshot = self.dispatch(command);
        if let Some(snapshot) = snapshot {
            self.apply(&snapshot);
        }
    }

    pub(crate) fn redo(&self) {
        let command = Redo;
        let snapshot = self.dispatch(command);
        if let Some(snapshot) = snapshot {
            self.apply(&snapshot);
        }
    }

    fn apply(&self, snapshot: &EditorSnapshot) {
        let mut keys = self.keys;
        let mut grid_layout = self.grid_layout;
        let restored_keys = self.game_reference.peek().parse_keys(snapshot.keys_text());
        keys.set(Some(restored_keys));
        if let Ok(restored_layout) = snapshot.layout_text().parse::<GridLayout>() {
            grid_layout.set(restored_layout);
        }
    }
}

impl Layer for UndoHistory {
    type Layer = ApplicationLayer;
}

impl ApplicationService for UndoHistory {}

impl SynchronousService<EditorHistory> for UndoHistory {
    type Repository = EditorHistoryRepository;

    fn repository(&self) -> &Self::Repository {
        &self.repository
    }
}

fn snapshot_from_state(
    keys: &Signal<Option<CustomKeys>>,
    game_reference: &Signal<GameReference>,
    grid_layout: &Signal<GridLayout>,
) -> EditorSnapshot {
    let keys_text = keys
        .peek()
        .as_ref()
        .map(|file| {
            game_reference
                .peek()
                .normalize_keys(file.clone())
                .to_string()
        })
        .unwrap_or_default();
    let grid_layout_text = grid_layout.peek().to_string();
    EditorSnapshot::from((keys_text, grid_layout_text))
}

impl UndoHistory {
    pub(crate) fn install_keyboard_shortcuts(self) {
        use std::cell::Cell;
        use std::rc::Rc;
        use wasm_bindgen::JsCast;
        use wasm_bindgen::closure::Closure;
        let Some(window) = web_sys::window() else {
            return;
        };
        let request_generation: Rc<Cell<u32>> = Rc::new(Cell::new(0));
        let mut keyboard_request = self.keyboard_request;
        let closure = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                let key = event.key();
                let is_z = key.eq_ignore_ascii_case("z");
                let is_y = key.eq_ignore_ascii_case("y");
                if !is_z && !is_y {
                    return;
                }
                if !(event.ctrl_key() || event.meta_key()) {
                    return;
                }
                if editable_target_is_focused() {
                    return;
                }
                event.prevent_default();
                let redo_request = is_y || (is_z && event.shift_key());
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
            },
        );
        let listener = closure.as_ref().unchecked_ref();
        let _ = window.add_event_listener_with_callback("keydown", listener);
        closure.forget();
    }
}

fn editable_target_is_focused() -> bool {
    use wasm_bindgen::JsCast;
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return false;
    };
    let Some(active_element) = document.active_element() else {
        return false;
    };
    let tag_name = active_element.tag_name().to_ascii_lowercase();
    if tag_name == "input" || tag_name == "textarea" || tag_name == "select" {
        return true;
    }
    active_element
        .dyn_ref::<web_sys::HtmlElement>()
        .is_some_and(web_sys::HtmlElement::is_content_editable)
}
