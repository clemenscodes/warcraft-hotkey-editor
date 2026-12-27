use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::EditorHistory;
use warcraft_keybinds::EditorSnapshot;

pub struct Undo;

impl Layer for Undo {
    type Layer = ApplicationLayer;
}

impl Command<EditorHistory> for Undo {
    type Outcome = Option<EditorSnapshot>;

    fn change_aggregate(self, mut history: EditorHistory) -> Change<EditorHistory, Self::Outcome> {
        let snapshot = history.undo();
        Change::from((history, snapshot))
    }
}
