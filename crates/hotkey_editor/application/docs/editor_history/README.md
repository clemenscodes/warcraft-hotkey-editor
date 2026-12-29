# The editor history

`SnapshotRecord` adds the present state of the editor to the history, `Undo` returns to the state
before it and `Redo` repeats an edit that was undone. `HistoryService` runs each of them over the driven
port `HistoryRepository`. A snapshot contains the hotkeys and the layout of the grid together, so one step
restores both.

A record after an undo removes the edits that were undone, as they no longer follow from the present
state. The rules live in the core of the history, and `EditorHistory` is what the other crates see of it.
