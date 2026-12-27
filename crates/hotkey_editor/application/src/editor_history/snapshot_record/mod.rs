use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::EditorHistory;
use warcraft_keybinds::EditorSnapshot;

pub struct SnapshotRecord {
    current: EditorSnapshot,
}

impl From<EditorSnapshot> for SnapshotRecord {
    fn from(current: EditorSnapshot) -> Self {
        Self { current }
    }
}

impl Layer for SnapshotRecord {
    type Layer = ApplicationLayer;
}

impl Command<EditorHistory> for SnapshotRecord {
    type Outcome = bool;

    fn change_aggregate(self, mut history: EditorHistory) -> Change<EditorHistory, Self::Outcome> {
        let record_outcome = history.record(self.current);
        Change::from((history, record_outcome))
    }
}
