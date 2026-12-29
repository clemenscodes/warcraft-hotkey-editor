use crate::custom_keys::command::KeysCommand;
use crate::identity::ObjectIdentity;
use crate::key::KeyCode;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeyAssignment {
    pub section: ObjectIdentity,
    pub key_code: KeyCode,
}

impl Layer for SystemHotkeyAssignment {
    type Layer = ApplicationLayer;
}

impl KeysCommand for SystemHotkeyAssignment {
    type Outcome = ();
}
