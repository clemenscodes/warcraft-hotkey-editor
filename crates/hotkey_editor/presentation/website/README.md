# hotkey_editor_presentation_website

The website of the hotkey editor, the program `hotkey_editor_website`: a page in WebAssembly, built
with Dioxus, that edits the `CustomKeys.txt` of a person. It has no server and stores everything in the
local storage of the browser.

| Page | Address | What it shows |
|---|---|---|
| Editor | `/` | the units of a race and the command cards of the selected unit |
| Collisions | `/collisions` | every collision of slots and keys |
| Resolver | `/resolve` | the plan that solves the collisions, before a person adopts it |

It is a pure presentation. It dispatches the commands of `hotkey_editor_application`, asks its queries
and composes them with the repositories of `hotkey_editor_infrastructure_repository_local_storage`. No
component decides about a key or a slot.

It belongs to the layer `presentation` and has the tags `hotkey_editor` and `presentation`. It is
compiled for `wasm32-unknown-unknown`, and its tests run on Linux.

| Task | What it does |
|---|---|
| `tailwind/build` | builds the stylesheet into `assets/tailwind.css` |
| `dx/bundle` | bundles the website for production |
| `dx/serve` | serves the website on `http://localhost:8123/warcraft-hotkey-editor/` and rebuilds it on every change, interactive |
| `tw-lint` | refuses a class that is not canonical or that conflicts with another |
| `playwright/test` | bundles the website and runs the browser suite under `e2e` in Chromium, Firefox and WebKit |

The suite under `e2e` serves the bundle and drives the real page. It selects components by their class,
so a component and the tests that name it change together.

## The book

- [The components](docs/components/README.md)
- [The drag](docs/drag/README.md)
- [The look](docs/look/README.md)
- [The services](docs/services/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
