# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. A row whose name contains `<crate>` is a row for every crate under
`crates`, and one whose name contains `<core>` is a row for every core.

| Output | Kind | What it is |
|---|---|---|
| `<crate>` | check | the crate, built and tested |
| `clippy-<crate>` | check | the lints of clippy over the crate and its tests |
| `coverage-<crate>` | check | the regions of the crate its tests reach |
| `compilation-web_assembly-<core>` | check | the core, compiled for a target without the standard library |
| `compilation-browser-hotkey_editor_infrastructure_repository_local_storage` | check | the stored keys and layouts, compiled for the browser |
| `compilation-browser-hotkey_editor_presentation_website` | check | the website, compiled for the browser |
| `gates` | check | every gate that judges the tree |
| `hotkey_editor_website` | package | the website as a directory of static files, ready for GitHub Pages |
| `default` | shell | the dev shell `warcraft_hotkey_editor` |
| `formatter` | formatter | the formatter of `nix fmt` |
