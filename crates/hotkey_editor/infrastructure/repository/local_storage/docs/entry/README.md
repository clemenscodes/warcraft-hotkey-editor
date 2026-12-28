# The entry

`BrowserEntry` is one entry of the local storage with its key and its notation. `EntryNotation` states
whether the text is stored as it is or compressed. The stores themselves come from `browser-kit`.

An error of the storage, such as a full or a disabled one, reaches the log of the browser and never
interrupts the page. Outside of the browser every load yields nothing and every save has no effect, so
the crates above are tested on Linux.
