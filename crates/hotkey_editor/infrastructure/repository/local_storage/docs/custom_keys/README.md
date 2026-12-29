# The custom keys

`CustomKeysRepository` fills the driven port `KeysRepository`. It reads the text of the hotkeys from the
signal of the page, which the website fills with the stored text when it starts.

A save writes the complete text of the file and then sets the signal, so the storage always contains
the exact text the download yields.
