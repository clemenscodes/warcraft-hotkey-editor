# The editor history

`EditorHistoryRepository` fills the driven port `HistoryRepository`. It sets the signal of the history at once and stores the text a second after the
last change. A generation makes every earlier delay void, so a series of edits is written once. A history
that equals the present one is not written at all.

The text is compressed, because every snapshot contains the complete hotkeys and the storage of a
browser is limited.
