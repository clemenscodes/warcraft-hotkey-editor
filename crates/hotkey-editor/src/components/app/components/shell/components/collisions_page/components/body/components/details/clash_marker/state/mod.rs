use warcraft_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ClashMarker {
    Hotkey { label: String },
    Position { coordinate: Coordinate },
}
