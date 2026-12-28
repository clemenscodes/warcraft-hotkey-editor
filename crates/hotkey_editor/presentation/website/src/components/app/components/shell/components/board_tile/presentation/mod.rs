use super::state::GridTileState;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum TileOccupancy {
    Occupancy,
    Vacancy,
}

impl From<GridTileState> for TileOccupancy {
    fn from(state: GridTileState) -> Self {
        match state {
            GridTileState::Occupancy | GridTileState::Selection | GridTileState::Command => {
                Self::Occupancy
            }
            GridTileState::Vacancy
            | GridTileState::DropTarget
            | GridTileState::BlockedDropTarget
            | GridTileState::HighlightState => Self::Vacancy,
        }
    }
}
