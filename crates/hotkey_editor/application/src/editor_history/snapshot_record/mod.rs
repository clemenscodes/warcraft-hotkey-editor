use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_editor_history::EditorHistory;
use keybind_core_editor_history::snapshot::EditorSnapshot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnapshotRecord {
    snapshot: EditorSnapshot,
}

impl From<EditorSnapshot> for SnapshotRecord {
    fn from(snapshot: EditorSnapshot) -> Self {
        Self { snapshot }
    }
}

impl Layer for SnapshotRecord {
    type Layer = ApplicationLayer;
}

impl Command<EditorHistory> for SnapshotRecord {
    type Outcome = ();

    fn change_aggregate(self, history: EditorHistory) -> Change<EditorHistory, Self::Outcome> {
        let history = history.record_snapshot(self.snapshot);
        Change::from((history, ()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_becomes_the_present_snapshot() {
        let first_snapshot = EditorSnapshot::from(("first keys", "first layout"));
        let second_snapshot = EditorSnapshot::from(("second keys", "second layout"));
        let history = EditorHistory::from(first_snapshot);

        let record = SnapshotRecord::from(second_snapshot.clone());
        let change = record.change_aggregate(history);

        assert_eq!(change.aggregate().present_snapshot(), &second_snapshot);
    }
}
