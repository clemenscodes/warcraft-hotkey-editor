# The custom keys

The commands and the queries of the hotkeys of a person, the content of a `CustomKeys.txt`.

| Command | What it changes |
|---|---|
| `HotkeyAssignment` | the key of one ability, or of its second state |
| `SystemHotkeyAssignment` | the key of the game itself, such as a hero, a control group or an item |
| `BindingSwap` | the keys of two system hotkeys, which change sides |
| `SlotMove` | the slot of an ability on the command card |
| `LayoutAdoption` | every hotkey whose slot has a key in the grid layout |
| `ConflictResolution` | the slots of every ability the plan of the resolver moves |

A `SlotMove` has two policies. The displacement policy decides what happens with the ability in the
target slot, and the hotkey policy decides whether the key follows the new slot.

| Query | What it derives |
|---|---|
| `SlotBindingQuery` | the key of a system hotkey, its label and the names that collide with it |
| `OverrideTargetQuery` | the ability a person edits, with its second state and its grid role |
| `UnitCollisionQuery` | the collisions of keys and of slots inside a unit |
| `CrossUnitCollisionQuery` | the collisions of slots between units that share an ability |
| `CollisionSummaryQuery` | the count of the collisions, for the badge of the toolbar |
| `ResolutionPreviewQuery` | the plan of the resolver, before a person adopts it |

A query of a view reads the hotkeys as they are and never repairs them. The parse of a file normalizes
it once, so every later reader sees complete values.
