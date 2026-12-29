mod mark;

pub use mark::TileMark;

use crate::coordinate::Coordinate;
use crate::hotkey::HotkeyToken;
use crate::slot::{IconPath, SlotIdentity};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tile {
    pub coordinate: Coordinate,
    pub slot_identity: Option<SlotIdentity>,
    pub name: String,
    pub icon: Option<IconPath>,
    pub hotkey_token: HotkeyToken,
    pub marks: BTreeSet<TileMark>,
}

impl Layer for Tile {
    type Layer = ApplicationLayer;
}

impl ReadModel for Tile {}

impl Tile {
    pub fn has_mark(&self, tile_mark: TileMark) -> bool {
        self.marks.contains(&tile_mark)
    }

    pub fn has_command(&self) -> bool {
        matches!(self.slot_identity, Some(SlotIdentity::Command { .. }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinate::{Column, Row};
    use crate::identity::ObjectIdentity;

    #[test]
    fn a_tile_of_a_command_has_its_own_marks_alone() {
        let command_identity = ObjectIdentity::from("CmdMove");
        let tile = Tile {
            coordinate: Coordinate::from((Column::LeftEdge, Row::Top)),
            slot_identity: Some(SlotIdentity::Command { command_identity }),
            name: String::from("Move"),
            icon: None,
            hotkey_token: HotkeyToken::EscapeKey,
            marks: BTreeSet::from([TileMark::DragHandle]),
        };

        assert!(tile.has_command());
        assert!(tile.has_mark(TileMark::DragHandle));
        assert!(!tile.has_mark(TileMark::Selection));
        let cell_tile = Tile {
            slot_identity: None,
            ..tile
        };
        assert!(!cell_tile.has_command());
    }
}
