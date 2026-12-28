# The aggregate service

`AggregateService` is the one application service of the editor. It is generic over the repository, so
the hotkeys, the grid layout and the history share the same path of a change: load, command, save.

The save belongs to the command. A command that returns has already stored its result, and no caller
saves anything. The outcome of the command is what the caller receives.
