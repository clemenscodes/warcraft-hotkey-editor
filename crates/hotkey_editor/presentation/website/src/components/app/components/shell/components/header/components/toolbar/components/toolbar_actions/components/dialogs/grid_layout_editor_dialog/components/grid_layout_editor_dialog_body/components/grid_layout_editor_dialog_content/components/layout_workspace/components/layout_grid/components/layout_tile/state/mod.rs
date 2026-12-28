use crate::components::app::components::shell::components::editable_keycap::EditableKeycapState;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum LayoutTileState {
    #[default]
    Idleness,
    EditState,
}

impl From<LayoutTileState> for EditableKeycapState {
    fn from(state: LayoutTileState) -> Self {
        match state {
            LayoutTileState::Idleness => Self::Idleness,
            LayoutTileState::EditState => Self::EditState,
        }
    }
}
