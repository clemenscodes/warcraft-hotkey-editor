use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::EditorHistory;
use warcraft_keybinds::EditorSnapshot;

pub struct RedoEditCommand;

impl Layer for RedoEditCommand {
    type Layer = ApplicationLayer;
}

impl Command<EditorHistory> for RedoEditCommand {
    type Outcome = Option<EditorSnapshot>;

    fn change_aggregate(self, mut history: EditorHistory) -> Change<EditorHistory, Self::Outcome> {
        let snapshot = history.redo();
        Change::from((history, snapshot))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::RedoEditCommand;
    use crate::services::undo::commands::assert_command;

    #[test]
    fn redo_edit_is_a_command() {
        assert_command::<RedoEditCommand>();
    }
}
