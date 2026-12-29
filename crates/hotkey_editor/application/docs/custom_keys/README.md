# The custom keys

The commands and the queries of the hotkeys of a person, the content of a `CustomKeys.txt`.

| Command | What it changes |
|---|---|
| `HotkeyAssignment` | the key of one ability, or of its second state |
| `SystemHotkeyAssignment` | the key of the game itself, such as a hero, a control group or an item |
| `BindingSwap` | the keys of two system hotkeys, which change sides |
| `SlotMove` | the slot of an ability on the command card |
| `KeysImport` | every hotkey, which the text of a person replaces |
| `LayoutAdoption` | every hotkey whose slot has a key in the grid layout |
| `ConflictResolution` | the slots of every ability the plan of the resolver moves |

A `SlotMove` states two decisions. `has_displacement` sends the ability in the target cell to the source
cell, and `has_hotkey_update` gives the ability the letter of its new cell.

| Query | What it derives |
|---|---|
| `SlotBindingQuery` | the key of a system hotkey, its label and the names that collide with it |
| `OverrideTargetQuery` | the ability a person edits, with its second state and its grid role |
| `UnitCollisionQuery` | the collisions of keys and of slots inside a unit |
| `CrossUnitCollisionQuery` | the collisions of slots between units that share an ability |
| `CollisionSummaryQuery` | the count of the collisions, for the badge of the toolbar |
| `GridQuery` | the tiles of a grid, one for each of its cells |
| `OccupantQuery` | the slot in a cell of a grid |
| `DropQuery` | whether a cell takes a slot, or which ability reserves it |
| `HotkeyConflictQuery` | the name of the other slot that has a hotkey already |
| `NormalFormQuery` | the text with every section the game reads |
| `TemplateGalleryQuery` | what each template looks like on the cards of a unit |
| `ResolutionPreviewQuery` | the plan of the resolver, before a person adopts it |

`KeysText` is the text of the file, and it is all the application stores. `KeysEditor` runs a command: it
reads the text from the driven port `KeysRepository`, has the driven port `KeyChangeModel` make the next
text of it, saves that text and returns what the command reports. A command without a text to change is
an error of the repository, and nothing is saved.

`KeyQueryModel` answers a query from a text and changes nothing. Both models have the command or the query
as a parameter, so a further one adds an implementation to an adapter and changes no port.
