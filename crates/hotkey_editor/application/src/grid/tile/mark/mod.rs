use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum TileMark {
    Selection,
    HotkeyConflict,
    PassiveBadge,
    DragHandle,
}

impl Layer for TileMark {
    type Layer = ApplicationLayer;
}
