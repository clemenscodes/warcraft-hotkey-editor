# The grid

What a person sees and does on a grid. A `Tile` is one cell with its icon, its hotkey and its marks. A
`GridBehavior` states which position of an ability counts: the one on the command card, the one in the
research menu or the one of the alternate form. `DropDecision` permits a drop, or names the ability whose
off state reserves the cell. `TierSelection` remembers the level a person looks at.

## The layout

`GridLayout` has a letter for every cell of the grid. `LayoutSelection` makes a layout the present one, and
`LayoutService` saves it through the driven port `LayoutRepository`. It changes no hotkey by itself:
`LayoutAdoption` of the custom keys does that.
