# The editor history

`SnapshotRecord` adds the present state of the editor to the history, `Undo` returns to the state
before it and `Redo` repeats an edit that was undone. A snapshot contains the hotkeys and the grid
layout together, so one step restores both.

A record after an undo removes the edits that were undone, as they no longer follow from the present
state.
