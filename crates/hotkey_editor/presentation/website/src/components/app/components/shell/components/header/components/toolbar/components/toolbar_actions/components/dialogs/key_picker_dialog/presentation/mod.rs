use super::model::KeyPickerDialogModel;
use super::state::{KeyPickerCell, KeyPickerCellState};
use crate::components::app::components::shell::components::key_picker_board::{
    KeyCell, KeyCellState, KeyColumn, KeyWidth,
};
use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPosition,
};
use dioxus::prelude::{Callback, EventHandler};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::hotkey::HotkeyToken;
use hotkey_editor_application::key::KeyCode;

pub(super) struct LetterColumnInputs {
    pub(super) rows: Vec<Vec<KeyPickerCell>>,
    pub(super) conflict_permission: bool,
}

impl From<LetterColumnInputs> for KeyColumn {
    fn from(inputs: LetterColumnInputs) -> Self {
        let mut column_rows: Vec<Vec<KeyCell>> = Vec::new();
        for row in &inputs.rows {
            let tooltip_position = TooltipPosition::TopSide;
            let last_index = row.len().saturating_sub(1);
            let mut cells: Vec<KeyCell> = Vec::new();
            for (key_index, cell) in row.iter().enumerate() {
                let token = cell.token();
                let key_code = KeyCode::from(token);
                let label = token.to_string();
                let width = match token.maybe_letter() {
                    Some(_) => KeyWidth::Standard,
                    None => KeyWidth::WideKey,
                };
                let anchor = if key_index == 0 {
                    TooltipAnchor::LeftSide
                } else if key_index == last_index {
                    TooltipAnchor::RightSide
                } else {
                    TooltipAnchor::Center
                };
                let cell_state = cell.state();
                let conflict_state = matches!(cell_state, KeyPickerCellState::Conflict { .. });
                let state = match cell_state {
                    KeyPickerCellState::Availability => KeyCellState::Availability,
                    KeyPickerCellState::CurrentKey => KeyCellState::CurrentKey,
                    KeyPickerCellState::Conflict { display_name } => {
                        let prefix = if inputs.conflict_permission {
                            "Pick to swap with"
                        } else {
                            "Already used by"
                        };
                        let tooltip = format!("{prefix} {display_name}");
                        KeyCellState::Conflict {
                            tooltip,
                            tooltip_position,
                            anchor,
                        }
                    }
                };
                let pick_permission = !conflict_state || inputs.conflict_permission;
                let board_cell = KeyCell::from((key_code, label, width, state, pick_permission));
                cells.push(board_cell);
            }
            column_rows.push(cells);
        }
        Self::from(column_rows)
    }
}

pub(super) struct KeyPickerDialogPresentation {
    pub(super) open_state: bool,
    pub(super) title: String,
    pub(super) columns: Vec<KeyColumn>,
    pub(super) pick_handler: EventHandler<KeyCode>,
    pub(super) close_handler: EventHandler<()>,
    pub(super) open_change_handler: Callback<bool>,
}

impl Layer for KeyPickerDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for KeyPickerDialogPresentation {
    type Model = KeyPickerDialogModel;
}

pub(super) fn use_key_picker_dialog_presentation(
    model: &KeyPickerDialogModel,
) -> KeyPickerDialogPresentation {
    let parent_close_handler = model.close_handler;
    let open_change_handler = Callback::new(move |_open_state: bool| parent_close_handler.call(()));
    let close_handler = EventHandler::new(move |()| parent_close_handler.call(()));
    let column_inputs = LetterColumnInputs {
        rows: model.rows.clone(),
        conflict_permission: model.conflict_permission,
    };
    let column = KeyColumn::from(column_inputs);
    let columns: Vec<KeyColumn> = vec![column];
    let letter_pick_handler = model.pick_handler;
    let pick_handler = EventHandler::new(move |code: KeyCode| {
        let token = HotkeyToken::try_from(code);
        letter_pick_handler.call(token.expect("a key of the board is a hotkey"));
    });
    let title = model.title.clone();
    KeyPickerDialogPresentation {
        open_state: model.open_state,
        title,
        columns,
        pick_handler,
        close_handler,
        open_change_handler,
    }
}
