mod grid;
mod role;

pub use grid::CommandGrid;
pub use role::GridRole;

use crate::identity::ObjectIdentity;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitGrids {
    pub unit_identity: ObjectIdentity,
    pub command_grids: Vec<CommandGrid>,
}

impl Layer for UnitGrids {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitGrids {}

impl UnitGrids {
    pub fn select_slots(&self, grid_role: GridRole) -> &[SlotIdentity] {
        let mut command_grids = self.command_grids.iter();
        let command_grid = command_grids.find(|command_grid| command_grid.grid_role == grid_role);
        command_grid.map_or(&[], |command_grid| &command_grid.slot_identities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_grid_has_no_slot() {
        let command_identity = ObjectIdentity::from("CmdMove");
        let slot_identities = vec![SlotIdentity::Command { command_identity }];
        let unit_grids = UnitGrids {
            unit_identity: ObjectIdentity::from("hpea"),
            command_grids: vec![CommandGrid {
                grid_role: GridRole::MainCommand,
                slot_identities: slot_identities.clone(),
            }],
        };

        assert_eq!(
            unit_grids.select_slots(GridRole::MainCommand),
            slot_identities
        );
        assert!(unit_grids.select_slots(GridRole::BuildMenu).is_empty());
    }
}
