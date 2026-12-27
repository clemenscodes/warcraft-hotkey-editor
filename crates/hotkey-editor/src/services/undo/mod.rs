pub mod commands;
pub mod context;

use crate::repository::editor_history_repository::EditorHistoryRepository;
use crate::services::undo::commands::record_snapshot_command::RecordSnapshotCommand;
use crate::services::undo::commands::redo_edit_command::RedoEditCommand;
use crate::services::undo::commands::undo_edit_command::UndoEditCommand;
use dioxus::prelude::*;
use stack_domain_driven_design_core::application_service::ApplicationService;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::dispatch::Dispatch;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::service::SynchronousService;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::EditorHistory;
use warcraft_keybinds::EditorHistoryIdentity;
use warcraft_keybinds::EditorSnapshot;
use warcraft_keybinds::GridLayout;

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
    grid_layout: Signal<GridLayout>,
    history: Signal<EditorHistory>,
    repository: EditorHistoryRepository,
    keyboard_request: Signal<Option<KeyboardUndoRequest>>,
    handled_request_generation: Signal<u32>,
}

impl UndoHistory {
    pub fn use_history(keys: Signal<Option<CustomKeys>>, grid_layout: Signal<GridLayout>) -> Self {
        let boot_present = snapshot_from_state(&keys, &grid_layout);
        let stored_history = EditorHistoryRepository::stored_history();
        let mut loaded_history = stored_history.unwrap_or_default();
        loaded_history.reseat_present(boot_present);
        let history = use_signal(|| loaded_history);
        let persist_generation = use_signal::<u32>(|| 0);
        let repository = EditorHistoryRepository::new(history, persist_generation);
        let keyboard_request = use_signal(|| None);
        let handled_request_generation = use_signal::<u32>(|| 0);
        Self {
            keys,
            grid_layout,
            history,
            repository,
            keyboard_request,
            handled_request_generation,
        }
    }

    pub(crate) fn handle_keyboard_request(&self) {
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
        self.history.read().can_undo()
    }

    pub(crate) fn can_redo(&self) -> bool {
        self.history.read().can_redo()
    }

    /// The history is held by its repository, which saves a change only when
    /// the timeline moved and writes it to localStorage a second later, so an
    /// edit that records nothing new costs nothing.
    fn dispatch<CommandType>(&self, command: CommandType) -> CommandType::Outcome
    where
        CommandType: Command<EditorHistory> + Send + 'static,
        CommandType::Outcome: Default + Send + 'static,
    {
        let identity = EditorHistoryIdentity;
        let dispatch = Dispatch::from((identity, command));
        let dispatched = self.try_dispatch_command(dispatch);
        dispatched.unwrap_or_default()
    }

    pub(crate) fn record(&self, current: EditorSnapshot) {
        let command = RecordSnapshotCommand::new(current);
        self.dispatch(command);
    }

    pub(crate) fn undo(&self) {
        let command = UndoEditCommand;
        let restored = self.dispatch(command);
        if let Some(snapshot) = restored {
            self.apply(&snapshot);
        }
    }

    pub(crate) fn redo(&self) {
        let command = RedoEditCommand;
        let restored = self.dispatch(command);
        if let Some(snapshot) = restored {
            self.apply(&snapshot);
        }
    }

    fn apply(&self, snapshot: &EditorSnapshot) {
        let mut keys = self.keys;
        let mut grid_layout = self.grid_layout;
        let restored_keys = CustomKeys::from_text(snapshot.keys_text());
        keys.set(Some(restored_keys));
        if let Ok(restored_layout) = GridLayout::try_from(snapshot.grid_layout_text()) {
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
    grid_layout: &Signal<GridLayout>,
) -> EditorSnapshot {
    let keys_text = keys
        .peek()
        .as_ref()
        .map(|file| file.normalize().to_string())
        .unwrap_or_default();
    let grid_layout_text = grid_layout.peek().to_storage_string();
    EditorSnapshot::new(keys_text, grid_layout_text)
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
                let redo_requested = is_y || (is_z && event.shift_key());
                let direction = if redo_requested {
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
