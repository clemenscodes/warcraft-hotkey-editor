use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::EditorHistory;
use warcraft_keybinds::EditorSnapshot;

pub struct RecordSnapshotCommand {
    current: EditorSnapshot,
}

impl RecordSnapshotCommand {
    pub fn new(current: EditorSnapshot) -> Self {
        Self { current }
    }
}

impl Layer for RecordSnapshotCommand {
    type Layer = ApplicationLayer;
}

impl Command<EditorHistory> for RecordSnapshotCommand {
    type Outcome = bool;

    fn change_aggregate(self, mut history: EditorHistory) -> Change<EditorHistory, Self::Outcome> {
        let record_outcome = history.record(self.current);
        Change::from((history, record_outcome))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::RecordSnapshotCommand;
    use crate::services::undo::commands::assert_command;

    #[test]
    fn record_snapshot_is_a_command() {
        assert_command::<RecordSnapshotCommand>();
    }
}
