# The custom keys

`CustomKeysRepository` reads the hotkeys from the signal of the page. Where the signal is empty it parses
the stored text, and where no text is stored the hotkeys are absent, which is the state before a person
loads a file.

A save writes the complete text of the file and then sets the signal, so the storage always contains
the exact text the download yields.
