use crate::snapshot::{EditorSnapshot, FIELD_SEPARATOR};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const GREATEST_DEPTH: usize = 40;
const RECORD_SEPARATOR: char = '\u{1E}';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct SnapshotStack {
    snapshots: Vec<EditorSnapshot>,
}

impl Layer for SnapshotStack {
    type Layer = DomainLayer;
}

impl ValueObject for SnapshotStack {}

impl SnapshotStack {
    pub(crate) fn maybe_newest_snapshot(&self) -> Option<&EditorSnapshot> {
        self.snapshots.last()
    }

    pub(crate) fn push_snapshot(self, snapshot: EditorSnapshot) -> Self {
        let mut snapshots = self.snapshots;
        snapshots.push(snapshot);
        Self { snapshots }
    }

    pub(crate) fn drop_newest_snapshot(self) -> Self {
        let mut snapshots = self.snapshots;
        snapshots.pop();
        Self { snapshots }
    }

    pub(crate) fn limit_depth(self) -> Self {
        let surplus = self.snapshots.len().saturating_sub(GREATEST_DEPTH);
        let snapshots = Vec::from_iter(self.snapshots.into_iter().skip(surplus));
        Self { snapshots }
    }
}

impl From<&str> for SnapshotStack {
    fn from(text: &str) -> Self {
        let records = text.split(RECORD_SEPARATOR);
        let fields = records.filter_map(|record| record.split_once(FIELD_SEPARATOR));
        let snapshots = Vec::from_iter(fields.map(EditorSnapshot::from));
        Self { snapshots }
    }
}

impl fmt::Display for SnapshotStack {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let snapshots = self.snapshots.iter();
        let records = Vec::from_iter(snapshots.map(EditorSnapshot::to_string));
        let separator = String::from(RECORD_SEPARATOR);
        let text = records.join(&separator);
        formatter.write_str(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::tests::fixture::snapshot_factory;

    #[test]
    fn a_stack_reads_as_its_records() {
        let snapshots = ["1", "2"].map(snapshot_factory);
        let empty_stack = SnapshotStack::default();
        let snapshot_stack = snapshots
            .into_iter()
            .fold(empty_stack, SnapshotStack::push_snapshot);

        let text = snapshot_stack.to_string();

        assert_eq!(text, "keys-1\u{1F}grid-1\u{1E}keys-2\u{1F}grid-2");
        assert_eq!(SnapshotStack::from(text.as_str()), snapshot_stack);
    }

    #[test]
    fn a_record_without_two_fields_is_left_out() {
        let text = "keys-1\u{1E}keys-2\u{1F}grid-2\u{1E}";

        let snapshot_stack = SnapshotStack::from(text);

        let expectation = SnapshotStack::default().push_snapshot(snapshot_factory("2"));
        assert_eq!(snapshot_stack, expectation);
    }
}
