# The editor history

`record_snapshot(snapshot)` makes a snapshot the present and forgets every redo. The present recorded
again changes nothing, so an editor that records after every undo and redo adds no history. A history
remembers a limited count of changes and forgets the oldest beyond it.

`undo_change()` and `redo_change()` move to the snapshot that `maybe_undo_snapshot()` and
`maybe_redo_snapshot()` yield, and change nothing where there is none.
`replace_present_snapshot(snapshot)` sets the present of a history an editor loads to the state the
editor starts with.

A history reads as a text an editor stores, and `EditorHistory::from(text)` is that history again. The
separators are control characters, which no keys and no layout contain. A part of the text that is no
snapshot is left out, so an editor always starts.
