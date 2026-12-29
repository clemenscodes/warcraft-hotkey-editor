use crate::editor_history::EditorSnapshot;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnapshotRecord {
    pub snapshot: EditorSnapshot,
}

impl Layer for SnapshotRecord {
    type Layer = ApplicationLayer;
}
