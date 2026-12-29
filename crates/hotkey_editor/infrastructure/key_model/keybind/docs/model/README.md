# The model

`KeyModel` has the game as `keybind` sees it and the templates. A text is parsed once: the model
remembers the last text with its keys, so the queries of a page that follow a change read the keys that
change has made. A clone shares the game, the templates and the present keys. The normal form of a
text is present as well, so a page that stores it at its start reads the text once.
