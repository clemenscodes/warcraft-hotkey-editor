use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPosition,
};
use hotkey_editor_application::key::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum KeyWidth {
    #[default]
    Standard,
    WideKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum KeyCellState {
    Availability,
    CurrentKey,
    Conflict {
        tooltip: String,
        tooltip_position: TooltipPosition,
        anchor: TooltipAnchor,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyCell {
    key_code: KeyCode,
    label: String,
    width: KeyWidth,
    state: KeyCellState,
    pick_permission: bool,
}

impl From<(KeyCode, String, KeyWidth, KeyCellState, bool)> for KeyCell {
    fn from(
        (key_code, label, width, state, pick_permission): (
            KeyCode,
            String,
            KeyWidth,
            KeyCellState,
            bool,
        ),
    ) -> Self {
        Self {
            key_code,
            label,
            width,
            state,
            pick_permission,
        }
    }
}

impl KeyCell {
    pub fn key_code(&self) -> KeyCode {
        self.key_code
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn width(&self) -> KeyWidth {
        self.width
    }

    pub fn state(&self) -> &KeyCellState {
        &self.state
    }

    pub fn pick_permission(&self) -> bool {
        self.pick_permission
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyColumn {
    rows: Vec<Vec<KeyCell>>,
}

impl From<Vec<Vec<KeyCell>>> for KeyColumn {
    fn from(rows: Vec<Vec<KeyCell>>) -> Self {
        Self { rows }
    }
}

impl KeyColumn {
    pub fn consume_rows(self) -> Vec<Vec<KeyCell>> {
        self.rows
    }

    pub fn pickable_codes(&self) -> Vec<KeyCode> {
        let mut codes: Vec<KeyCode> = Vec::new();
        for row in &self.rows {
            for cell in row {
                if cell.pick_permission() {
                    let code = cell.key_code();
                    codes.push(code);
                }
            }
        }
        codes
    }
}
