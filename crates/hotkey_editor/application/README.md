# hotkey_editor_application

The use cases of the hotkey editor: the commands that change the hotkeys, the grid layout and the
history of a person, and the queries that derive a view from them. The aggregates `CustomKeys`,
`GridLayout` and `EditorHistory` come from `warcraft-data`, and a repository of the infrastructure
stores each of them.

`AggregateService` performs a command: it loads the aggregate from its repository, lets the command
change it and saves the result through the same repository. A query changes nothing. It reads the catalog of the game through `GameReference`, and the hotkeys as they are.

It belongs to the layer `application` and has the tags `hotkey_editor` and `application`. Its tests
are pure and run with `cargo nextest run --profile debug -p hotkey_editor_application`.

## The book

- [The aggregate service](docs/aggregate_service/README.md)
- [The custom keys](docs/custom_keys/README.md)
- [The editor history](docs/editor_history/README.md)
- [The game reference](docs/game_reference/README.md)
- [The grid layout](docs/grid_layout/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
