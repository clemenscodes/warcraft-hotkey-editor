use warcraft_keybinds::GridCoordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ClashMarker {
    Hotkey { label: String },
    Position { coordinate: GridCoordinate },
}
