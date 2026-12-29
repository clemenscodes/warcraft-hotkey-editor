# hotkey_editor_infrastructure_repository_local_storage

The repositories of the hotkey editor over the local storage of the browser. The editor has no server,
so the browser of a person is the only location of their hotkeys.

`CustomKeysRepository`, `GridLayoutRepository` and `EditorHistoryRepository` fill the driven ports
`KeysRepository`, `LayoutRepository` and `HistoryRepository` of `hotkey_editor_application`. Each of them
writes into the signal the components read and into the storage. The hotkeys and the layout are stored in the same step, the history
once it has been at rest for a second.

| Entry of the storage | What it contains |
|---|---|
| `warcraft-hotkey-editor.custom-keys` | the complete text of the `CustomKeys.txt` |
| `warcraft-hotkey-editor.grid-layout` | the letters of the grid layout |
| `warcraft-hotkey-editor.undo-history` | the snapshots a person can undo and redo, compressed |
| `warcraft-hotkey-editor.update-hotkeys-on-move` | whether a move of an ability changes its key |
| `warcraft-hotkey-editor.onboarding-seen` | whether a person has closed the hint of the first visit |

The names of the entries and their formats stay as they are, because every browser of a person contains
them already.

It belongs to the layer `infrastructure` and has the tags `hotkey_editor` and `infrastructure`. It is
compiled for the browser as well as for Linux, where no storage exists and every load yields nothing.

## The book

- [The custom keys](docs/custom_keys/README.md)
- [The editor history](docs/editor_history/README.md)
- [The entry](docs/entry/README.md)
- [The first visit](docs/first_visit/README.md)
- [The grid layout](docs/grid_layout/README.md)
- [The hotkey preference](docs/hotkey_preference/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
