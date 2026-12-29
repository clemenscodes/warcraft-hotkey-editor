use crate::command_card::GridRole;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CommandGrid {
    pub grid_role: GridRole,
    pub slot_identities: Vec<SlotIdentity>,
}

impl Layer for CommandGrid {
    type Layer = ApplicationLayer;
}

impl ReadModel for CommandGrid {}
