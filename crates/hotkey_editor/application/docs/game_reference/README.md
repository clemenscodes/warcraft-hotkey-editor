# The game reference

`GameReference` combines the catalog of the game with the hotkeys the game has by default. It parses
the text of a file, normalizes the hotkeys against the catalog and imports the file of a person over
the present hotkeys. Every command and query that needs the game receives it as a value, so nothing in
this crate reads a global.

The catalog is large. A clone of a `GameReference` shares it.
