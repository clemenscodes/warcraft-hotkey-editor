# hotkey_editor_core_grid_layout

The layout of the grid of the hotkey editor. `GridLayout` in `lib.rs` is an `Entity` and an
`AggregateRoot` of `domain_driven_design_application`. It has a letter for each of its cells, row by row,
and no letter twice. Every change consumes a layout and returns the next one.

It builds without the standard library, and only `hotkey_editor_application` names it. The crate
belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p hotkey_editor_core_grid_layout`.

## The book

- [The error](docs/error/README.md)
- [The grid layout](docs/grid_layout/README.md)
- [The identity](docs/identity/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
