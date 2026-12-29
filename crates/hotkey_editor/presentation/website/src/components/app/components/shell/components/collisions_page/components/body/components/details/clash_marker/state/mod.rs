use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ClashMarker {
    Hotkey { label: String },
    Position { coordinate: Coordinate },
}
