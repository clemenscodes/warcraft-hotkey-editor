use super::data::BoardKey;
use super::state::BoardSection;
use crate::components::app::components::shell::components::key_picker_board::KeyCell;
use crate::components::app::components::shell::components::key_picker_board::KeyCellState;
use crate::components::app::components::shell::components::key_picker_board::KeyColumn;
use crate::components::app::components::shell::components::key_picker_board::KeyWidth;
use crate::components::app::components::shell::components::tooltip::TooltipAnchor;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use dioxus::prelude::{Callback, EventHandler, Signal, WritableExt, use_effect, use_signal};
use hotkey_editor_application::key::KeyCode;
use std::collections::BTreeMap;

pub(super) struct ColumnInputs<'frame> {
    pub(super) section: BoardSection,
    pub(super) rows: &'static [&'static [BoardKey]],
    pub(super) current_code: KeyCode,
    pub(super) conflicts: &'frame BTreeMap<KeyCode, Vec<String>>,
}

impl From<&ColumnInputs<'_>> for KeyColumn {
    fn from(inputs: &ColumnInputs) -> Self {
        let total_row_count = inputs.rows.len();
        let mut rows: Vec<Vec<KeyCell>> = Vec::new();
        for (row_index, row) in inputs.rows.iter().enumerate() {
            let bottom_row_state = row_index + 2 >= total_row_count;
            let tooltip_position = if bottom_row_state {
                TooltipPosition::TopSide
            } else {
                TooltipPosition::BottomSide
            };
            let last_index = row.len().saturating_sub(1);
            let mut cells: Vec<KeyCell> = Vec::new();
            for (key_index, entry) in row.iter().enumerate() {
                let code = KeyCode::try_from(entry.virtual_key);
                let code = code.expect("every key of the board has a code");
                let label = entry.label.to_string();
                let conflict_names = inputs.conflicts.get(&code);
                let width = match inputs.section {
                    BoardSection::Keyboard => {
                        let wide_state = matches!(
                            entry.label,
                            "Space" | "Mouse4" | "Mouse5" | "Backspace"
                        );
                        if wide_state {
                            KeyWidth::WideKey
                        } else {
                            KeyWidth::Standard
                        }
                    }
                    BoardSection::Numpad => KeyWidth::Standard,
                };
                let anchor = match inputs.section {
                    BoardSection::Keyboard => {
                        if key_index == 0 {
                            TooltipAnchor::LeftSide
                        } else if key_index == last_index {
                            TooltipAnchor::RightSide
                        } else {
                            TooltipAnchor::Center
                        }
                    }
                    BoardSection::Numpad => TooltipAnchor::RightSide,
                };
                let state = if code == inputs.current_code {
                    KeyCellState::CurrentKey
                } else if let Some(conflict_names) = conflict_names {
                    let name_list = conflict_names.join(", ");
                    let tooltip = format!("Already used by {name_list}");
                    KeyCellState::Conflict {
                        tooltip,
                        tooltip_position,
                        anchor,
                    }
                } else {
                    KeyCellState::Availability
                };
                let pick_permission = true;
                let cell = KeyCell::from((code, label, width, state, pick_permission));
                cells.push(cell);
            }
            rows.push(cells);
        }
        Self::from(rows)
    }
}

pub(super) struct SystemKeyPickerDialogShell {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
    pub(super) title: String,
    pub(super) columns: Vec<KeyColumn>,
    pub(super) pick_handler: EventHandler<KeyCode>,
    pub(super) board_close_handler: EventHandler<()>,
}

impl From<&PickerDialogPresentation> for SystemKeyPickerDialogShell {
    fn from(model: &PickerDialogPresentation) -> Self {
        let mut open_signal = model.open_state;
        let open_state = open_signal();
        let open_change_handler = Callback::new(move |open_state| open_signal.set(open_state));
        let title = model.title.clone();
        let columns = model.columns.clone();
        let pick_handler = model.pick_handler;
        let board_close_handler = model.board_close_handler;
        Self {
            open_state,
            open_change_handler,
            title,
            columns,
            pick_handler,
            board_close_handler,
        }
    }
}
use super::data::KEYBOARD_ROWS;
use super::data::NUMPAD_ROWS;
use super::model::PickerDialogModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct PickerDialogPresentation {
    pub(super) open_state: Signal<bool>,
    pub(super) title: String,
    pub(super) columns: Vec<KeyColumn>,
    pub(super) pick_handler: EventHandler<KeyCode>,
    pub(super) board_close_handler: EventHandler<()>,
}

pub(super) fn use_system_key_picker(props: &PickerDialogModel) -> PickerDialogPresentation {
    let title = props.title.clone();
    let parent_close_handler = props.close_handler;
    let pick_handler = props.pick_handler;
    let mut open_state = use_signal(|| props.open_state);
    use_effect(move || {
        if !open_state() {
            parent_close_handler.call(());
        }
    });
    let board_close_handler = EventHandler::new(move |_event: ()| open_state.set(false));
    let keyboard_inputs = ColumnInputs {
        section: BoardSection::Keyboard,
        rows: KEYBOARD_ROWS,
        current_code: props.current_code,
        conflicts: &props.conflicts,
    };
    let numpad_inputs = ColumnInputs {
        section: BoardSection::Numpad,
        rows: NUMPAD_ROWS,
        current_code: props.current_code,
        conflicts: &props.conflicts,
    };
    let keyboard = KeyColumn::from(&keyboard_inputs);
    let numpad = KeyColumn::from(&numpad_inputs);
    let columns: Vec<KeyColumn> = vec![keyboard, numpad];
    PickerDialogPresentation {
        open_state,
        title,
        columns,
        pick_handler,
        board_close_handler,
    }
}

impl Layer for PickerDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for PickerDialogPresentation {
    type Model = PickerDialogModel;
}
