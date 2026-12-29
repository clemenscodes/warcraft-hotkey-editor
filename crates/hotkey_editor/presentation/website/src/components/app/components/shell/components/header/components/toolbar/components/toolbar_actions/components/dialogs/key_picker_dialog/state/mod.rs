use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum KeyPickerCellState {
    Availability,
    CurrentKey,
    Conflict { display_name: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyPickerCell {
    token: HotkeyToken,
    state: KeyPickerCellState,
}

impl From<(HotkeyToken, KeyPickerCellState)> for KeyPickerCell {
    fn from((token, state): (HotkeyToken, KeyPickerCellState)) -> Self {
        Self { token, state }
    }
}

impl KeyPickerCell {
    pub fn token(&self) -> HotkeyToken {
        self.token
    }

    pub fn state(&self) -> &KeyPickerCellState {
        &self.state
    }
}
