use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::EditorHistory;
use warcraft_keybinds::EditorSnapshot;

pub struct UndoEditCommand;

impl Layer for UndoEditCommand {
    type Layer = ApplicationLayer;
}

impl Command<EditorHistory> for UndoEditCommand {
    type Outcome = Option<EditorSnapshot>;

    fn change_aggregate(self, mut history: EditorHistory) -> Change<EditorHistory, Self::Outcome> {
        let restored = history.undo();
        Change::from((history, restored))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::UndoEditCommand;
    use crate::services::undo::commands::assert_command;

    #[test]
    fn undo_edit_is_a_command() {
        assert_command::<UndoEditCommand>();
    }
}
