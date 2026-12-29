# The ubiquitous language

| Word | What it means |
|---|---|
| Drop Newest Snapshot | To remove the newest snapshot of a stack. |
| Editor History | The history of an editor: its present snapshot, the snapshots an undo restores and the snapshots a redo restores. |
| Editor History Identity | The identity of the history of an editor, which has a single history. |
| Editor Snapshot | The state of an editor that an undo restores: the text of its keys and the text of its layout. |
| Field | The text of the keys or the text of the layout in the text of a snapshot. |
| Field Separator | The control character between the two fields of a snapshot. |
| Greatest Depth | The greatest count of the snapshots a stack contains after a change of the editor. |
| Group Separator | The control character between two groups of a history. |
| History | The edits a person can undo and redo. |
| Hotkey Editor Core Editor History | The crate hotkey_editor_core_editor_history, the history of an editor. |
| Index | The index of a snapshot in its stack. |
| Keys Text | The text of the file `CustomKeys.txt` in a snapshot. |
| Layout Text | The text of the layout of the grid in a snapshot. |
| Limit Depth | To remove the oldest snapshots of a stack beyond the greatest depth. |
| Maybe Newest Snapshot | The newest snapshot of a stack, where it has any. |
| Maybe Redo Snapshot | The snapshot the next redo restores, where there is any. |
| Maybe Undo Snapshot | The snapshot the next undo restores, where there is any. |
| Name | A name in the text of an error. |
| Present End | The end of the present snapshot in the text of a history. |
| Present Field | A field of the present snapshot. |
| Present Snapshot | The snapshot of the present state of the editor. |
| Present Text | The text of the present snapshot. |
| Push Snapshot | To add a snapshot to a stack as its newest. |
| Record | The text of a snapshot in the text of a stack. |
| Record Separator | The control character between two snapshots of a stack. |
| Record Snapshot | To make a snapshot the present and the present before it the newest snapshot of the undo stack. |
| Redo Change | To restore the snapshot the last undo replaced. |
| Redo Stack | The snapshots a redo restores. |
| Redo Text | The text of the redo stack. |
| Replace Present Snapshot | To replace the present snapshot and leave both stacks as they are. |
| Separator | The text of a separator. |
| Snapshot | The snapshot of an editor, and the module of it. |
| Snapshot Stack | Snapshots of an editor, the newest last. |
| Stack | The module of the stack of snapshots. |
| Stack Text | The text of both stacks of a history. |
| Surplus | The count of the snapshots beyond the greatest depth. |
| Text | The text of a history or a stack, as an editor stores it. |
| Undo | The return to the state before an edit. |
| Undo Change | To restore the newest snapshot of the undo stack. |
| Undo End | The end of the undo stack in the text of both stacks. |
| Undo Stack | The snapshots an undo restores. |
| Undo Text | The text of the undo stack. |
