use crate::command_card::GridRole;
use crate::key::letter::Letter;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyCollision {
    pub grid_role: GridRole,
    pub letter: Letter,
    pub slot_identities: Vec<SlotIdentity>,
}

impl Layer for HotkeyCollision {
    type Layer = ApplicationLayer;
}

impl ReadModel for HotkeyCollision {}
