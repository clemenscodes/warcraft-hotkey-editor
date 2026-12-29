# hotkey_editor_infrastructure_key_model_keybind

The rules of a `CustomKeys.txt`, answered by the context `keybind` of `warcraft-data`. `KeyModel` fills the
driven ports `KeyChangeModel`, `KeyQueryModel` and, for the grids, the names of the slots and the system
hotkeys, `GameModel` of `hotkey_editor_application`. It is an `AntiCorruptionLayer`: every value is
translated on its way in and out, so neither context knows a type of the other.

It belongs to the infrastructure and has the tags `hotkey_editor` and `infrastructure`. Its tests run over
the catalog of the game that `warcraft-data` embeds, with
`cargo nextest run --profile debug -p hotkey_editor_infrastructure_key_model_keybind`.

## The book

- [The command](docs/command/README.md)
- [The model](docs/model/README.md)
- [The query](docs/query/README.md)
- [The translation](docs/translation/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
