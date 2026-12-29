use crate::custom_keys::command::KeysCommand;
use crate::hotkey::HotkeyTarget;
use crate::hotkey::HotkeyToken;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyAssignment {
    pub target: HotkeyTarget,
    pub hotkey_token: Option<HotkeyToken>,
}

impl Layer for HotkeyAssignment {
    type Layer = ApplicationLayer;
}

impl KeysCommand for HotkeyAssignment {
    type Outcome = ();
}
