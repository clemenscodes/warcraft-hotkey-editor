# Warcraft III Hotkey Editor

A web-based editor for Warcraft III: Reforged `CustomKeys.txt` files.
Pick a unit, inspect its command card, drag commands onto new slots,
change hotkeys, and export a file the game can load.

**Live:** <https://clemenscodes.github.io/warcraft-hotkey-editor/>

The app is built with [Dioxus](https://dioxuslabs.com), compiles to
WebAssembly, and runs entirely in the browser. There is no server,
account system, telemetry, or file upload to a backend.

## What It Does

- Inspect units, heroes, buildings, abilities, items, upgrades, and
  system hotkeys from the bundled Warcraft III: Reforged data.
- Edit command-card positions visually on the same 4x3 grid Warcraft III
  uses in-game.
- Override hotkeys and positions for unit commands, hero abilities,
  research levels, build menus, inventory slots, control groups, and hero
  selection.
- Highlight hotkey conflicts on the currently selected unit.
- Start from a built-in QWERTY, QWERTZ (by Neo), or default Warcraft III
  template.
- Export a complete `CustomKeys.txt` file that can be copied into the
  Warcraft III custom-keybindings folder.

## Using The Export

1. Open the live editor.
2. Import an existing `CustomKeys.txt`, or start from one of the bundled
   templates.
3. Edit the command cards and system hotkeys.
4. Download `CustomKeys.txt`.
5. Put it in Warcraft III's custom-keybindings directory:

```text
Documents/Warcraft III/CustomKeyBindings/CustomKeys.txt
```

Then enable custom hotkeys in the Warcraft III options menu.

## Development

The flake contains every tool, and `docs/TOOLCHAIN.md` describes them:

```bash
nix develop
moon run hotkey_editor_presentation_website:dx/serve
```

The page is served on `http://localhost:8123/warcraft-hotkey-editor/`. The gate of the tree, with the
tests in Chromium, Firefox and WebKit, and the static website in `./result`:

```bash
nix develop --command moon ci --downstream deep --include-relations
nix build .#hotkey_editor_website
```

Without Nix, Docker does the same:

```bash
docker compose up --build hotkey-editor
docker compose up --build website
docker compose run --build --rm e2e
```

The first command serves the page and rebuilds it on every change, the second serves the finished
website, and the third runs the browser tests.

## Documents

- [The finished product](docs/ROADMAP.md)
- [The architecture](docs/ARCHITECTURE.md)
- [The style](docs/STYLE.md)
- [The gates](docs/GATES.md)
- [The outputs of the flake](docs/OUTPUTS.md)
- [The website](crates/hotkey_editor/presentation/website/README.md)

The data of the game comes from [`warcraft-data`](https://github.com/clemenscodes/warcraft-data).

## License

Source code: **AGPL-3.0-only**. See [`LICENSE`](LICENSE).

Bundled Warcraft III assets and game data: **property of Blizzard
Entertainment**. See [`DISCLAIMER.md`](DISCLAIMER.md).
