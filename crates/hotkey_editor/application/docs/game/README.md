# The game

The questions about the game itself, which no hotkey changes. `GameGuide` answers a query through the
driven port `GameModel`.

| Query | What it answers |
|---|---|
| `UnitFilter` | the units a search finds, in their groups |
| `DefaultUnitQuery` | the unit a race opens with |
| `UnitRosterQuery` | every unit of the game |
| `UnitGridsQuery` | the grids of a unit |
| `UnitProfileQuery` | the name and the description of a unit |
| `UnitStatisticsQuery` | the statistics of a unit, or of a hero at a level |
| `MatchupQuery` | how an attack type fares against a defense type |
| `ObjectQuery` | the name, the icon, the race and the mode of an object |
| `IdentityQuery` | the identity a text names |
| `SlotNameQuery` | the name of a slot |
| `SystemHotkeysQuery` | the hotkeys that belong to no unit |
| `VersionQuery` | the version of the game |

Where an object is unknown, the answer is absent.
