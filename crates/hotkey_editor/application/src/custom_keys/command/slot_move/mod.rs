use crate::coordinate::Coordinate;
use crate::custom_keys::command::KeysCommand;
use crate::grid::GridBehavior;
use crate::grid::layout::GridLayout;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotMove {
    pub grid_layout: GridLayout,
    pub slot_identities: Arc<[SlotIdentity]>,
    pub source_slot: SlotIdentity,
    pub target: Coordinate,
    pub grid_behavior: GridBehavior,
    pub has_displacement: bool,
    pub has_hotkey_update: bool,
}

impl Layer for SlotMove {
    type Layer = ApplicationLayer;
}

impl KeysCommand for SlotMove {
    type Outcome = ();
}
