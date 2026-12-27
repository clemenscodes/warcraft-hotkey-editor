use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_editor_history::EditorHistory;
use keybind_core_editor_history::snapshot::EditorSnapshot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Undo;

impl Layer for Undo {
    type Layer = ApplicationLayer;
}

impl Command<EditorHistory> for Undo {
    type Outcome = Option<EditorSnapshot>;

    fn change_aggregate(self, history: EditorHistory) -> Change<EditorHistory, Self::Outcome> {
        let snapshot = history.maybe_undo_snapshot().cloned();
        let history = history.undo_change();
        Change::from((history, snapshot))
    }
}
