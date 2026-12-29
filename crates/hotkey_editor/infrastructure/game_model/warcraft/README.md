# hotkey_editor_infrastructure_game_model_warcraft

The game itself, answered by the context `warcraft` of `warcraft-data`. `GameModel` fills the driven port
`GameModel` of `hotkey_editor_application` for the units, their statistics and the matchups. It is an
`AntiCorruptionLayer`: every value is translated on its way in and out, so neither context knows a
type of the other.

It belongs to the infrastructure and has the tags `hotkey_editor` and `infrastructure`. Its tests run over
the catalog of the game that `warcraft-data` embeds, with
`cargo nextest run --profile debug -p hotkey_editor_infrastructure_game_model_warcraft`.

## The book

- [The model](docs/model/README.md)
- [The query](docs/query/README.md)
- [The translation](docs/translation/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
