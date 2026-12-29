use hotkey_editor_application::key::letter::Letter;
use super::components::grid_layout_editor_dialog_body::components::grid_layout_editor_dialog_content::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileState;
use super::components::grid_layout_editor_dialog_body::components::grid_layout_editor_dialog_content::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use super::data::LETTER_ROWS;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCell;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCellState;
use crate::services::grid_layout::service::GridLayoutService;
use dioxus::prelude::{Callback, DragData, Event, EventHandler, FormEvent, MouseEvent, ReadableExt, Signal, WritableExt, use_signal};
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Clone, Copy)]
pub(super) struct GridCellContext {
    pub(super) grid_layout: Signal<GridLayout>,
    pub(super) editing_layout_tile: Signal<Option<Coordinate>>,
    pub(super) dragging_layout_tile: Signal<Option<Coordinate>>,
    pub(super) grid_layout_service: GridLayoutService,
    pub(super) layout: GridLayout,
    pub(super) editing_snapshot: Option<Coordinate>,
}

impl GridCellContext {
    fn compose_cell(&self, coordinate: Coordinate) -> LayoutTileView {
        let mut editing_layout_tile = self.editing_layout_tile;
        let mut dragging_layout_tile = self.dragging_layout_tile;
        let grid_layout = self.grid_layout;
        let grid_layout_service = self.grid_layout_service;
        let current_letter = self.layout.letter(coordinate).to_string();
        let edit_state = self.editing_snapshot == Some(coordinate);
        let state = if edit_state {
            LayoutTileState::EditState
        } else {
            LayoutTileState::Idleness
        };
        let label = if edit_state {
            String::from("…")
        } else {
            current_letter
        };
        let drag_start_handler = EventHandler::new(move |_event: Event<DragData>| {
            dragging_layout_tile.set(Some(coordinate));
        });
        let drag_end_handler = EventHandler::new(move |_event: Event<DragData>| {
            dragging_layout_tile.set(None);
        });
        let drag_movement_handler = EventHandler::new(move |event: Event<DragData>| {
            event.prevent_default();
        });
        let drop_handler = EventHandler::new(move |event: Event<DragData>| {
            event.prevent_default();
            let source_option = *dragging_layout_tile.read();
            let Some(source_cell) = source_option else {
                return;
            };
            if source_cell == coordinate {
                dragging_layout_tile.set(None);
                return;
            }
            let current_layout = *grid_layout.read();
            let next_layout = current_layout.swap_letters(source_cell, coordinate);
            grid_layout_service.select(next_layout);
            dragging_layout_tile.set(None);
        });
        let click_handler = EventHandler::new(move |_event: MouseEvent| {
            editing_layout_tile.set(Some(coordinate));
        });
        LayoutTileView {
            state,
            label,
            coordinate,
            drag_start_handler,
            drag_end_handler,
            drag_movement_handler,
            drop_handler,
            click_handler,
        }
    }
}

pub(super) struct LayoutGridCells {
    pub(super) cells: Vec<LayoutTileView>,
}

impl LayoutGridCells {
    pub(super) fn compose(context: &GridCellContext) -> Self {
        let cells = GridLayout::resolve_coordinates()
            .map(|coordinate| context.compose_cell(coordinate))
            .collect();
        Self { cells }
    }

    pub(super) fn cells(self) -> Vec<LayoutTileView> {
        self.cells
    }
}

#[derive(Clone, Copy)]
pub(super) struct LayoutPickerContext {
    pub(super) layout: GridLayout,
    pub(super) active_cell: Coordinate,
}

pub(super) struct LayoutPickerBoard {
    pub(super) rows: Vec<Vec<KeyPickerCell>>,
}

impl LayoutPickerBoard {
    pub(super) fn compose(context: &LayoutPickerContext) -> Self {
        let layout = context.layout;
        let active_cell = context.active_cell;
        let current_letter = layout.letter(active_cell);
        let rows = LETTER_ROWS
            .iter()
            .map(|row| {
                row.iter()
                    .map(|&letter| {
                        let letter = Letter::try_from(letter)
                            .expect("QWERTY layout letters are A to Z");
                        let token = HotkeyToken::from(letter);
                        let state = if letter == current_letter {
                            KeyPickerCellState::CurrentKey
                        } else if let Some(partner_position) = layout.maybe_coordinate(letter) {
                            let row = u8::from(partner_position.row());
                            let column = u8::from(partner_position.column());
                            let display_name = format!("Column {column} Row {row}");
                            KeyPickerCellState::Conflict { display_name }
                        } else {
                            KeyPickerCellState::Availability
                        };
                        KeyPickerCell::from((token, state))
                    })
                    .collect()
            })
            .collect();
        Self { rows }
    }

    pub(super) fn rows(self) -> Vec<Vec<KeyPickerCell>> {
        self.rows
    }
}
use super::model::GridLayoutEditorDialogModel;
use crate::services::announcer::context::use_announcer;
use crate::services::custom_keys::context::use_custom_keys_service;
use crate::services::editor::state::context::use_editor_state;
use crate::services::grid_layout::context::use_grid_layout;
use crate::services::grid_layout::context::use_grid_layout_service;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;

pub(super) struct GridLayoutEditorDialogPresentation {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
    pub(super) title: String,
    pub(super) cells: Vec<LayoutTileView>,
    pub(super) toggle_state: bool,
    pub(super) toggle_handler: EventHandler<FormEvent>,
    pub(super) adoption_handler: EventHandler<MouseEvent>,
    pub(super) picker_state: bool,
    pub(super) picker_title: String,
    pub(super) picker_rows: Vec<Vec<KeyPickerCell>>,
    pub(super) picker_conflict_permission: bool,
    pub(super) pick_handler: EventHandler<HotkeyToken>,
    pub(super) picker_close_handler: EventHandler<()>,
}

impl Layer for GridLayoutEditorDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for GridLayoutEditorDialogPresentation {
    type Model = GridLayoutEditorDialogModel;
}

pub(super) struct LayoutActions {
    pub(super) adoption_handler: EventHandler<MouseEvent>,
    pub(super) pick_handler: EventHandler<HotkeyToken>,
    pub(super) picker_close_handler: EventHandler<()>,
    pub(super) dialog_open_change_handler: Callback<bool>,
    pub(super) toggle_state: bool,
    pub(super) toggle_handler: EventHandler<FormEvent>,
}

fn compose_update_text(changed_count: usize) -> String {
    let hotkey_word = if changed_count == 1 {
        "HOTKEY"
    } else {
        "HOTKEYS"
    };
    format!("{changed_count} {hotkey_word} UPDATED")
}

fn use_layout_actions(
    grid_layout: Signal<GridLayout>,
    editing_layout_tile: Signal<Option<Coordinate>>,
    hotkey_update_state: Signal<bool>,
    open_change_handler: Callback<bool>,
) -> LayoutActions {
    let mut editing_layout_tile = editing_layout_tile;
    let mut hotkey_update_state = hotkey_update_state;
    let custom_keys_service = use_custom_keys_service();
    let grid_layout_service = use_grid_layout_service();
    let announcer = use_announcer();
    let adoption_handler = EventHandler::new(move |_event: MouseEvent| {
        let snapshot = *grid_layout.read();
        let changed_count = custom_keys_service.adopt_grid_layout(snapshot);
        if changed_count > 0 {
            let message = compose_update_text(changed_count);
            let title = String::from("GRID APPLIED");
            let announcement = Announcement::from((
                Status::Success,
                title,
                Some(message),
                Lifetime::default(),
            ));
            announcer.dispatch_command(announcement);
        }
        open_change_handler.call(false);
    });
    let pick_handler = EventHandler::new(move |token: HotkeyToken| {
        let Some(active_cell) = *editing_layout_tile.read() else {
            return;
        };
        let letter = token.maybe_letter();
        let letter = letter.expect("the picker of the grid shows letters alone");
        let current_layout = *grid_layout.read();
        let next_layout = current_layout.assign_letter(active_cell, letter);
        grid_layout_service.select(next_layout);
        editing_layout_tile.set(None);
    });
    let picker_close_handler = EventHandler::new(move |_event: ()| editing_layout_tile.set(None));
    let dialog_open_change_handler = Callback::new(move |_open_state: bool| {
        let picker_open_state = editing_layout_tile.read().is_some();
        if picker_open_state {
            return;
        }
        editing_layout_tile.set(None);
        open_change_handler.call(false);
    });
    let toggle_state = *hotkey_update_state.read();
    let toggle_handler = EventHandler::new(move |_event: FormEvent| {
        let current_value = *hotkey_update_state.read();
        hotkey_update_state.set(!current_value);
    });
    LayoutActions {
        adoption_handler,
        pick_handler,
        picker_close_handler,
        dialog_open_change_handler,
        toggle_state,
        toggle_handler,
    }
}

pub(super) fn use_grid_layout_editor_dialog(
    props: &GridLayoutEditorDialogModel,
) -> GridLayoutEditorDialogPresentation {
    let grid_layout = use_grid_layout();
    let editor_state = use_editor_state();
    let hotkey_update_state = editor_state.hotkey_update_state();
    let open_change_handler = props.open_change_handler;
    let editing_layout_tile = use_signal::<Option<Coordinate>>(|| None);
    let dragging_layout_tile = use_signal::<Option<Coordinate>>(|| None);
    let grid_layout_service = use_grid_layout_service();
    let layout_snapshot = *grid_layout.read();
    let editing_snapshot = *editing_layout_tile.read();

    let cell_context = GridCellContext {
        grid_layout,
        editing_layout_tile,
        dragging_layout_tile,
        grid_layout_service,
        layout: layout_snapshot,
        editing_snapshot,
    };
    let grid_cells = LayoutGridCells::compose(&cell_context);
    let cells = grid_cells.cells();

    let picker_state = editing_snapshot.is_some();
    let picker_rows: Vec<Vec<KeyPickerCell>> = if let Some(active_cell) = editing_snapshot {
        let picker_context = LayoutPickerContext {
            layout: layout_snapshot,
            active_cell,
        };
        let board = LayoutPickerBoard::compose(&picker_context);
        board.rows()
    } else {
        Vec::new()
    };

    let actions = use_layout_actions(
        grid_layout,
        editing_layout_tile,
        hotkey_update_state,
        open_change_handler,
    );

    let open_state = props.open_state;
    let title = String::from("Global Hotkey Layout");
    let picker_title = String::from("Pick a grid key");
    let picker_conflict_permission = true;

    GridLayoutEditorDialogPresentation {
        open_state,
        open_change_handler: actions.dialog_open_change_handler,
        title,
        cells,
        toggle_state: actions.toggle_state,
        toggle_handler: actions.toggle_handler,
        adoption_handler: actions.adoption_handler,
        picker_state,
        picker_title,
        picker_rows,
        picker_conflict_permission,
        pick_handler: actions.pick_handler,
        picker_close_handler: actions.picker_close_handler,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn an_update_of_one_hotkey_is_singular() {
        let counts = [1, 2];

        let texts = counts.map(compose_update_text);

        assert_eq!(texts, ["1 HOTKEY UPDATED", "2 HOTKEYS UPDATED"]);
    }
}
