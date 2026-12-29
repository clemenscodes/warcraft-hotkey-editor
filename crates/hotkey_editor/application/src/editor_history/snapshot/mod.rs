use crate::custom_keys::KeysText;
use crate::grid::layout::GridLayout;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hotkey_editor_core_editor_history::snapshot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct EditorSnapshot {
    pub keys_text: KeysText,
    pub grid_layout: GridLayout,
}

impl Layer for EditorSnapshot {
    type Layer = ApplicationLayer;
}

impl From<EditorSnapshot> for snapshot::EditorSnapshot {
    fn from(editor_snapshot: EditorSnapshot) -> Self {
        let layout_text = editor_snapshot.grid_layout.to_string();
        Self::from((editor_snapshot.keys_text.text(), layout_text.as_str()))
    }
}

impl From<&snapshot::EditorSnapshot> for EditorSnapshot {
    fn from(editor_snapshot: &snapshot::EditorSnapshot) -> Self {
        let grid_layout = editor_snapshot.layout_text().parse().unwrap_or_default();
        Self {
            keys_text: KeysText::from(editor_snapshot.keys_text()),
            grid_layout,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_reads_the_same_after_a_translation() {
        let editor_snapshot = EditorSnapshot {
            keys_text: KeysText::from("[AHbz]"),
            grid_layout: "WQERASDFZXCV".parse().expect("the text is a layout"),
        };

        let core_snapshot = snapshot::EditorSnapshot::from(editor_snapshot.clone());

        assert_eq!(EditorSnapshot::from(&core_snapshot), editor_snapshot);
    }

    #[test]
    fn a_layout_text_that_is_no_layout_yields_the_default_layout() {
        let core_snapshot = snapshot::EditorSnapshot::from(("", "Q"));

        let editor_snapshot = EditorSnapshot::from(&core_snapshot);

        assert_eq!(editor_snapshot, EditorSnapshot::default());
    }
}
