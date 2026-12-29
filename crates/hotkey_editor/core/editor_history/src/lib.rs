#![no_std]

extern crate alloc;

pub mod identity;
pub mod snapshot;

mod stack;

use core::fmt;
use domain_driven_design_application::aggregate_root::AggregateRoot;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use identity::EditorHistoryIdentity;
use snapshot::{EditorSnapshot, FIELD_SEPARATOR};
use stack::SnapshotStack;

const GROUP_SEPARATOR: char = '\u{1D}';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct EditorHistory {
    identity: EditorHistoryIdentity,
    present_snapshot: EditorSnapshot,
    undo_stack: SnapshotStack,
    redo_stack: SnapshotStack,
}

impl Layer for EditorHistory {
    type Layer = DomainLayer;
}

impl Entity for EditorHistory {
    type Identity = EditorHistoryIdentity;

    fn identity(&self) -> &Self::Identity {
        &self.identity
    }
}

impl AggregateRoot for EditorHistory {}

impl EditorHistory {
    pub fn present_snapshot(&self) -> &EditorSnapshot {
        &self.present_snapshot
    }

    pub fn maybe_undo_snapshot(&self) -> Option<&EditorSnapshot> {
        self.undo_stack.maybe_newest_snapshot()
    }

    pub fn maybe_redo_snapshot(&self) -> Option<&EditorSnapshot> {
        self.redo_stack.maybe_newest_snapshot()
    }

    pub fn record_snapshot(self, snapshot: EditorSnapshot) -> Self {
        if snapshot == self.present_snapshot {
            return self;
        }
        let undo_stack = self.undo_stack.push_snapshot(self.present_snapshot);
        Self {
            identity: self.identity,
            present_snapshot: snapshot,
            undo_stack: undo_stack.limit_depth(),
            redo_stack: SnapshotStack::default(),
        }
    }

    pub fn undo_change(self) -> Self {
        let Some(snapshot) = self.maybe_undo_snapshot().cloned() else {
            return self;
        };
        Self {
            identity: self.identity,
            present_snapshot: snapshot,
            undo_stack: self.undo_stack.drop_newest_snapshot(),
            redo_stack: self.redo_stack.push_snapshot(self.present_snapshot),
        }
    }

    pub fn redo_change(self) -> Self {
        let Some(snapshot) = self.maybe_redo_snapshot().cloned() else {
            return self;
        };
        Self {
            identity: self.identity,
            present_snapshot: snapshot,
            undo_stack: self.undo_stack.push_snapshot(self.present_snapshot),
            redo_stack: self.redo_stack.drop_newest_snapshot(),
        }
    }

    pub fn replace_present_snapshot(self, present_snapshot: EditorSnapshot) -> Self {
        Self {
            present_snapshot,
            ..self
        }
    }
}

impl From<EditorSnapshot> for EditorHistory {
    fn from(present_snapshot: EditorSnapshot) -> Self {
        Self::default().replace_present_snapshot(present_snapshot)
    }
}

impl From<&str> for EditorHistory {
    fn from(text: &str) -> Self {
        let present_end = text.split_once(GROUP_SEPARATOR);
        let (present_text, stack_text) = present_end.unwrap_or((text, ""));
        let undo_end = stack_text.split_once(GROUP_SEPARATOR);
        let (undo_text, redo_text) = undo_end.unwrap_or((stack_text, ""));
        let present_fields = present_text.split_once(FIELD_SEPARATOR);
        let present_snapshot = present_fields.map(EditorSnapshot::from);
        Self {
            identity: EditorHistoryIdentity,
            present_snapshot: present_snapshot.unwrap_or_default(),
            undo_stack: SnapshotStack::from(undo_text),
            redo_stack: SnapshotStack::from(redo_text),
        }
    }
}

impl fmt::Display for EditorHistory {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            identity: _,
            present_snapshot,
            undo_stack,
            redo_stack,
        } = self;
        write!(
            formatter,
            "{present_snapshot}{GROUP_SEPARATOR}{undo_stack}{GROUP_SEPARATOR}{redo_stack}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::tests::fixture::snapshot_factory;
    use alloc::string::ToString;

    #[test]
    fn a_history_is_the_aggregate_root_of_its_identity() {
        let snapshot = snapshot_factory("1");

        let editor_history = EditorHistory::from(snapshot);

        assert_eq!(editor_history.identity(), &EditorHistoryIdentity);
    }

    #[test]
    fn a_recorded_snapshot_becomes_the_present_and_clears_the_redo() {
        let editor_history = EditorHistory::from(snapshot_factory("1"))
            .record_snapshot(snapshot_factory("2"))
            .undo_change();

        let next_editor_history = editor_history.record_snapshot(snapshot_factory("3"));

        let snapshot = snapshot_factory("1");
        assert_eq!(
            next_editor_history.present_snapshot(),
            &snapshot_factory("3")
        );
        assert_eq!(next_editor_history.maybe_undo_snapshot(), Some(&snapshot));
        assert_eq!(next_editor_history.maybe_redo_snapshot(), None);
    }

    #[test]
    fn the_present_recorded_again_changes_nothing() {
        let editor_history = EditorHistory::from(snapshot_factory("1"));

        let next_editor_history = editor_history
            .clone()
            .record_snapshot(snapshot_factory("1"));

        assert_eq!(next_editor_history, editor_history);
        assert_eq!(next_editor_history.maybe_undo_snapshot(), None);
    }

    #[test]
    fn a_redo_restores_what_the_undo_changed() {
        let editor_history = EditorHistory::from(snapshot_factory("1"))
            .record_snapshot(snapshot_factory("2"));

        let next_editor_history = editor_history.clone().undo_change();
        let last_editor_history = next_editor_history.clone().redo_change();

        let snapshot = snapshot_factory("2");
        assert_eq!(
            next_editor_history.present_snapshot(),
            &snapshot_factory("1")
        );
        assert_eq!(next_editor_history.maybe_redo_snapshot(), Some(&snapshot));
        assert_eq!(last_editor_history, editor_history);
    }

    #[test]
    fn an_undo_and_a_redo_without_a_snapshot_change_nothing() {
        let editor_history = EditorHistory::from(snapshot_factory("1"));

        let next_editor_history = editor_history.clone().undo_change();
        let last_editor_history = editor_history.clone().redo_change();

        assert_eq!(next_editor_history, editor_history);
        assert_eq!(last_editor_history, editor_history);
    }

    #[test]
    fn a_history_forgets_its_oldest_snapshots() {
        let snapshots = (1..=45).map(|index| snapshot_factory(&index.to_string()));
        let empty_editor_history = EditorHistory::from(snapshot_factory("0"));
        let editor_history = snapshots.fold(empty_editor_history, EditorHistory::record_snapshot);

        let first_editor_history = (0..40).fold(editor_history, |next_editor_history, _| {
            next_editor_history.undo_change()
        });

        assert_eq!(
            first_editor_history.present_snapshot(),
            &snapshot_factory("5")
        );
        assert_eq!(first_editor_history.maybe_undo_snapshot(), None);
    }

    #[test]
    fn a_new_present_leaves_the_stacks_as_they_are() {
        let editor_history = EditorHistory::from(snapshot_factory("1"))
            .record_snapshot(snapshot_factory("2"));

        let next_editor_history = editor_history.replace_present_snapshot(snapshot_factory("3"));

        let snapshot = snapshot_factory("1");
        assert_eq!(
            next_editor_history.present_snapshot(),
            &snapshot_factory("3")
        );
        assert_eq!(next_editor_history.maybe_undo_snapshot(), Some(&snapshot));
    }

    #[test]
    fn a_history_survives_its_text() {
        let editor_history = EditorHistory::from(snapshot_factory("1"))
            .record_snapshot(snapshot_factory("2"))
            .record_snapshot(snapshot_factory("3"))
            .undo_change();

        let text = editor_history.to_string();

        let expectation = concat!(
            "keys-2\u{1F}grid-2\u{1D}",
            "keys-1\u{1F}grid-1\u{1D}",
            "keys-3\u{1F}grid-3"
        );
        assert_eq!(text, expectation);
        assert_eq!(EditorHistory::from(text.as_str()), editor_history);
    }

    #[test]
    fn a_stored_text_is_read_and_written_unchanged() {
        let history_text = concat!(
            "[AHbz]\nHotkey=Q\nButtonpos=0,2\n\u{1F}QWERASDFZXCV\u{1D}",
            "[AHbz]\nHotkey=B\nButtonpos=0,2\n\u{1F}QWERASDFZXCV\u{1E}",
            "[AHbz]\nHotkey=W\nButtonpos=0,2\n\u{1F}QWERTYUIOPAS\u{1D}",
            "[AHbz]\nHotkey=E\nButtonpos=0,2\n\u{1F}QWERASDFZXCV"
        );

        let editor_history = EditorHistory::from(history_text);

        let undo_snapshot = EditorSnapshot::from((
            "[AHbz]\nHotkey=W\nButtonpos=0,2\n",
            "QWERTYUIOPAS",
        ));
        assert_eq!(editor_history.maybe_undo_snapshot(), Some(&undo_snapshot));
        assert_eq!(editor_history.to_string(), history_text);
    }

    #[test]
    fn a_text_of_no_history_is_an_empty_history() {
        let texts = ["", "keys-1"];

        let editor_histories = texts.map(EditorHistory::from);

        let empty_editor_history = EditorHistory::default();
        assert_eq!(
            editor_histories,
            [empty_editor_history.clone(), empty_editor_history]
        );
    }
}
