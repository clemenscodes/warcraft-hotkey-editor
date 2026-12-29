# hotkey_editor_core_editor_history

The history of the hotkey editor. `EditorHistory` in `lib.rs` is an `Entity` and an
`AggregateRoot` of `domain_driven_design_application`. It contains the present `snapshot::EditorSnapshot`,
the snapshots an undo restores and the snapshots a redo restores. Every change consumes a history
and returns the next one. The text of a history is stored in the browser of every visitor, so its form
never changes.

It builds without the standard library, and only `hotkey_editor_application` names it. The crate
belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p hotkey_editor_core_editor_history`.

## The book

- [The editor history](docs/editor_history/README.md)
- [The identity](docs/identity/README.md)
- [The snapshot](docs/snapshot/README.md)
- [The stack](docs/stack/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
