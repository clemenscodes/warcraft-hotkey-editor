# hotkey_editor_application

The use cases of the hotkey editor: the commands that change the hotkeys, the layout of the grid and the
history of a person, and the queries that show the game and the hotkeys. The crate publishes every port
of the hotkey editor and the types that cross them. It names no crate but its cores
`hotkey_editor_core_editor_history` and `hotkey_editor_core_grid_layout`, and no value of a core crosses a
port.

| Driven port | What it needs from the world |
|---|---|
| `KeysRepository` | the stored text of the hotkeys |
| `LayoutRepository` | the stored layout of the grid |
| `HistoryRepository` | the stored history of the editor |
| `KeyChangeModel`, `KeyQueryModel` | the rules of the game for a `CustomKeys.txt` |
| `GameModel` | the units, the abilities and the matchups of the game |

It belongs to the layer `application` and has the tags `hotkey_editor` and `application`. Its tests
are pure and run with `cargo nextest run --profile debug -p hotkey_editor_application`.

## The book

- [The collision](docs/collision/README.md)
- [The combat](docs/combat/README.md)
- [The command card](docs/command_card/README.md)
- [The coordinate](docs/coordinate/README.md)
- [The custom keys](docs/custom_keys/README.md)
- [The editor history](docs/editor_history/README.md)
- [The game](docs/game/README.md)
- [The grid](docs/grid/README.md)
- [The hotkey](docs/hotkey/README.md)
- [The identity](docs/identity/README.md)
- [The key](docs/key/README.md)
- [The matchup](docs/matchup/README.md)
- [The race](docs/race/README.md)
- [The resolution](docs/resolution/README.md)
- [The slot](docs/slot/README.md)
- [The statistics](docs/statistics/README.md)
- [The system hotkey](docs/system_hotkey/README.md)
- [The template](docs/template/README.md)
- [The unit](docs/unit/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
