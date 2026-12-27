use super::components::grid_layout_editor_dialog_body::components::grid_layout_editor_dialog_content::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileState;
use super::components::grid_layout_editor_dialog_body::components::grid_layout_editor_dialog_content::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use super::data::QWERTY_ROWS;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCell;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCellState;
use crate::services::grid_layout::service::GridLayoutService;
use dioxus::prelude::{Callback, DragData, Event, EventHandler, FormEvent, MouseEvent, ReadableExt, Signal, WritableExt, use_signal};
use warcraft_keybinds::COMMAND_GRID_COLUMNS;
use warcraft_keybinds::COMMAND_GRID_ROWS;
use warcraft_keybinds::ColumnIndex;
use warcraft_keybinds::GridCoordinate;
use warcraft_keybinds::GridLayout;
use warcraft_keybinds::HotkeyToken;
use warcraft_keybinds::RowIndex;

#[derive(Clone, Copy)]
pub(super) struct GridCellContext {
    pub(super) grid_layout: Signal<GridLayout>,
    pub(super) editing_layout_tile: Signal<Option<GridCoordinate>>,
    pub(super) dragging_layout_tile: Signal<Option<GridCoordinate>>,
    pub(super) grid_layout_service: GridLayoutService,
    pub(super) layout: GridLayout,
    pub(super) editing_snapshot: Option<GridCoordinate>,
}

impl GridCellContext {
    fn cell(&self, coordinate: GridCoordinate) -> LayoutTileView {
        let mut editing_layout_tile = self.editing_layout_tile;
        let mut dragging_layout_tile = self.dragging_layout_tile;
        let grid_layout = self.grid_layout;
        let grid_layout_service = self.grid_layout_service;
        let column_index = coordinate.column();
        let row_index = coordinate.row();
        let letter_option = self.layout.letter_at(column_index, row_index);
        let current_letter = letter_option
            .map(|letter| letter.to_string())
            .unwrap_or_default();
        let edit_state = self.editing_snapshot == Some(coordinate);
        let state = if edit_state {
            LayoutTileState::Editing
        } else {
            LayoutTileState::Idle
        };
        let label = if edit_state {
            String::from("…")
        } else {
            current_letter
        };
        let ondragstart = EventHandler::new(move |_event: Event<DragData>| {
            dragging_layout_tile.set(Some(coordinate));
        });
        let ondragend = EventHandler::new(move |_event: Event<DragData>| {
            dragging_layout_tile.set(None);
        });
        let ondragover = EventHandler::new(move |event: Event<DragData>| {
            event.prevent_default();
        });
        let ondrop = EventHandler::new(move |event: Event<DragData>| {
            event.prevent_default();
            let source_option = *dragging_layout_tile.read();
            let Some(source_cell) = source_option else {
                return;
            };
            let source_column = u8::from(source_cell.column());
            let source_row = u8::from(source_cell.row());
            let target_column = u8::from(coordinate.column());
            let target_row = u8::from(coordinate.row());
            if source_column == target_column && source_row == target_row {
                dragging_layout_tile.set(None);
                return;
            }
            let mut next_layout = *grid_layout.read();
            next_layout.swap_cells(source_column, source_row, target_column, target_row);
            grid_layout_service.select(next_layout);
            dragging_layout_tile.set(None);
        });
        let onclick = EventHandler::new(move |_event: MouseEvent| {
            editing_layout_tile.set(Some(coordinate));
        });
        LayoutTileView {
            state,
            label,
            coordinate,
            ondragstart,
            ondragend,
            ondragover,
            ondrop,
            onclick,
        }
    }
}

pub(super) struct LayoutGridCells {
    pub(super) cells: Vec<LayoutTileView>,
}

impl LayoutGridCells {
    pub(super) fn build(context: &GridCellContext) -> Self {
        let mut cells: Vec<LayoutTileView> = Vec::new();
        for row in 0..COMMAND_GRID_ROWS {
            for column in 0..COMMAND_GRID_COLUMNS {
                let column_index =
                    ColumnIndex::try_from(column).expect("column is within the command grid");
                let row_index = RowIndex::try_from(row).expect("row is within the command grid");
                let coordinate = GridCoordinate::new(column_index, row_index);
                let cell = context.cell(coordinate);
                cells.push(cell);
            }
        }
        Self { cells }
    }

    pub(super) fn into_cells(self) -> Vec<LayoutTileView> {
        self.cells
    }
}

#[derive(Clone, Copy)]
pub(super) struct LayoutPickerContext {
    pub(super) layout: GridLayout,
    pub(super) active_cell: GridCoordinate,
}

pub(super) struct LayoutPickerBoard {
    pub(super) rows: Vec<Vec<KeyPickerCell>>,
}

impl LayoutPickerBoard {
    pub(super) fn build(context: &LayoutPickerContext) -> Self {
        let layout = context.layout;
        let active_cell = context.active_cell;
        let current_letter = layout
            .letter_at(active_cell.column(), active_cell.row())
            .map(|character| character.to_ascii_uppercase());
        let rows = QWERTY_ROWS
            .iter()
            .map(|row| {
                row.iter()
                    .map(|&letter| {
                        let token = HotkeyToken::try_from(letter)
                            .expect("QWERTY layout letters are A to Z");
                        let upper_letter = letter.to_ascii_uppercase();
                        let state = if Some(upper_letter) == current_letter {
                            KeyPickerCellState::Current
                        } else if let Some(partner_position) =
                            layout.position_for_letter(upper_letter)
                        {
                            let row = u8::from(partner_position.row());
                            let column = u8::from(partner_position.column());
                            let display_name = format!("Column {column} Row {row}");
                            KeyPickerCellState::Conflict { display_name }
                        } else {
                            KeyPickerCellState::Available
                        };
                        KeyPickerCell::from((token, state))
                    })
                    .collect()
            })
            .collect();
        Self { rows }
    }

    pub(super) fn into_rows(self) -> Vec<Vec<KeyPickerCell>> {
        self.rows
    }
}
use super::model::GridLayoutEditorDialogModel;
use crate::services::announcer::context::use_announcer;
use crate::services::customkeys::context::use_custom_keys_service;
use crate::services::editor_state::context::use_editor_state;
use crate::services::grid_layout::context::use_grid_layout;
use crate::services::grid_layout::context::use_grid_layout_service;
use domain_driven_design_core::command::SynchronousCommandHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;

pub(super) struct GridLayoutEditorDialogPresentation {
    pub(super) is_open: bool,
    pub(super) on_open_change: Callback<bool>,
    pub(super) title: String,
    pub(super) cells: Vec<LayoutTileView>,
    pub(super) toggle_state: bool,
    pub(super) on_toggle: EventHandler<FormEvent>,
    pub(super) on_apply: EventHandler<MouseEvent>,
    pub(super) picker_open: bool,
    pub(super) picker_title: String,
    pub(super) picker_rows: Vec<Vec<KeyPickerCell>>,
    pub(super) picker_allow_conflict_pick: bool,
    pub(super) on_pick: EventHandler<HotkeyToken>,
    pub(super) on_picker_close: EventHandler<()>,
}

impl Layer for GridLayoutEditorDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for GridLayoutEditorDialogPresentation {
    type Model = GridLayoutEditorDialogModel;
}

pub(super) struct LayoutActions {
    pub(super) on_apply: EventHandler<MouseEvent>,
    pub(super) on_pick: EventHandler<HotkeyToken>,
    pub(super) on_picker_close: EventHandler<()>,
    pub(super) on_dialog_open_change: Callback<bool>,
    pub(super) toggle_state: bool,
    pub(super) on_toggle: EventHandler<FormEvent>,
}

fn use_layout_actions(
    grid_layout: Signal<GridLayout>,
    editing_layout_tile: Signal<Option<GridCoordinate>>,
    update_hotkeys_on_move: Signal<bool>,
    on_open_change: Callback<bool>,
) -> LayoutActions {
    let mut editing_layout_tile = editing_layout_tile;
    let mut update_hotkeys_on_move = update_hotkeys_on_move;
    let custom_keys_service = use_custom_keys_service();
    let grid_layout_service = use_grid_layout_service();
    let announcer = use_announcer();
    let on_apply = EventHandler::new(move |_event: MouseEvent| {
        let snapshot = *grid_layout.read();
        let changed_count = custom_keys_service.apply_grid_layout(snapshot);
        if changed_count > 0 {
            let hotkey_word = if changed_count == 1 {
                "HOTKEY"
            } else {
                "HOTKEYS"
            };
            let message = format!("{changed_count} {hotkey_word} UPDATED");
            let title = String::from("GRID APPLIED");
            let announcement =
                Announcement::from((Status::Success, title, Some(message), Lifetime::default()));
            announcer.dispatch_command(announcement);
        }
        on_open_change.call(false);
    });
    let on_pick = EventHandler::new(move |token: HotkeyToken| {
        let Some(active_cell) = *editing_layout_tile.read() else {
            return;
        };
        let Ok(letter) = char::try_from(token) else {
            return;
        };
        let mut next_layout = *grid_layout.read();
        let active_column = u8::from(active_cell.column());
        let active_row = u8::from(active_cell.row());
        next_layout.assign_unique(active_column, active_row, letter);
        grid_layout_service.select(next_layout);
        editing_layout_tile.set(None);
    });
    let on_picker_close = EventHandler::new(move |_event: ()| editing_layout_tile.set(None));
    let on_dialog_open_change = Callback::new(move |is_open: bool| {
        if is_open {
            on_open_change.call(true);
            return;
        }
        let picker_is_open = editing_layout_tile.read().is_some();
        if picker_is_open {
            return;
        }
        editing_layout_tile.set(None);
        on_open_change.call(false);
    });
    let toggle_state = *update_hotkeys_on_move.read();
    let on_toggle = EventHandler::new(move |_event: FormEvent| {
        let current = *update_hotkeys_on_move.read();
        update_hotkeys_on_move.set(!current);
    });
    LayoutActions {
        on_apply,
        on_pick,
        on_picker_close,
        on_dialog_open_change,
        toggle_state,
        on_toggle,
    }
}

pub(super) fn use_grid_layout_editor_dialog(
    props: &GridLayoutEditorDialogModel,
) -> GridLayoutEditorDialogPresentation {
    let grid_layout = use_grid_layout();
    let editor_state = use_editor_state();
    let update_hotkeys_on_move = editor_state.update_hotkeys_on_move();
    let on_open_change = props.on_open_change;
    let editing_layout_tile = use_signal::<Option<GridCoordinate>>(|| None);
    let dragging_layout_tile = use_signal::<Option<GridCoordinate>>(|| None);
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
    let grid_cells = LayoutGridCells::build(&cell_context);
    let cells = grid_cells.into_cells();

    let picker_open = editing_snapshot.is_some();
    let picker_rows: Vec<Vec<KeyPickerCell>> = if let Some(active_cell) = editing_snapshot {
        let picker_context = LayoutPickerContext {
            layout: layout_snapshot,
            active_cell,
        };
        let board = LayoutPickerBoard::build(&picker_context);
        board.into_rows()
    } else {
        Vec::new()
    };

    let actions = use_layout_actions(
        grid_layout,
        editing_layout_tile,
        update_hotkeys_on_move,
        on_open_change,
    );

    let is_open = props.open;
    let title = String::from("Global Hotkey Layout");
    let picker_title = String::from("Pick a grid key");
    let picker_allow_conflict_pick = true;

    GridLayoutEditorDialogPresentation {
        is_open,
        on_open_change: actions.on_dialog_open_change,
        title,
        cells,
        toggle_state: actions.toggle_state,
        on_toggle: actions.on_toggle,
        on_apply: actions.on_apply,
        picker_open,
        picker_title,
        picker_rows,
        picker_allow_conflict_pick,
        on_pick: actions.on_pick,
        on_picker_close: actions.on_picker_close,
    }
}
