#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum GridTileState {
    #[default]
    Vacancy,
    Occupancy,
    Command,
    Selection,
    DropTarget,
    BlockedDropTarget,
    HighlightState,
}
