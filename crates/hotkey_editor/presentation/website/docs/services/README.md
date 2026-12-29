# The services

A service is what the components share: a signal of the page with the operations on it, handed down
through a context. The services of the hotkeys, the grid layout and the history dispatch the commands
of the application and answer its queries.

`EditorModel` composes the two adapters that know the game, over a single catalog. It is the only module
that names `warcraft-data`, and every other one speaks the types of `hotkey_editor_application`.

- A command writes the storage and the signal, so a component only dispatches and never saves.
- Before every change the history records a snapshot, so each change can be undone.
- `report_rejection` shows a refused command as a toast and writes it to the log. No refusal is silent.

Every query reads the complete hotkeys, so a component that shows one small part of them reads it
through `use_memo`. The memo runs again after every change and renders the component only when its own
part is different.

## The navigation

The address of the page contains the race, the mode, the unit, the search and the selected collision, so
every view can be shared and the button Back of the browser works. `ViewNavigationContext` is the one
writer of the address. A scroll of the pager replaces the present address, and a choice adds a new one.

A service that computes its first value reads its signal with `peek`. A subscription there, together with
an effect that writes the same signal, renders forever.
