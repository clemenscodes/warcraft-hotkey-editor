# The collision

A unit has a collision where two of its commands have the same hotkey or the same position. `UnitReport`
lists these conflicts for each unit. `CrossUnitReport` lists the abilities that several units share and
whose positions meet in one cell: moving the ability on one unit moves it on every other.

`CollisionSummary` counts both, for the badge of the toolbar.
