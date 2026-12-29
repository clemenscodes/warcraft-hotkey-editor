# warcraft_hotkey_editor

The dev shell of the repository, entered with `nix develop`. It has the Rust toolchain of
`rust-toolchain.toml`, moon, nextest, LLVM for the coverage, the formatter of the flake, jq, and
`gates` with every tool `gates check` calls: nixfmt, statix, deadnix, shellcheck and mdbook.

On every entry it installs `gates commit` as the hook `commit-msg` of git, and it runs
`moon sync`, because `.moon/workspace.yml` turns the sync of the pipeline off: so the schemas under
`.moon/cache/schemas` that every configuration of moon names in its `$schema` exist.

It puts the rustfmt of `nix/flake/packages/rustfmt` before the toolchain on `PATH` and names it in
`RUSTFMT`, so `rustfmt`, `cargo fmt` and rust-analyzer know the option `assignment_rhs_break` that
`rustfmt.toml` sets, as `docs/TOOLCHAIN.md` states.

It names `gates test`, which runs every test in a process of its own within a bound of time, in
`NATIVE_TEST_RUNNER`, which the `moon.yml` of every native end-to-end crate hands to cargo as its
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER`, the runner its check names in Nix.

`.envrc` at the root enters this shell through nix-direnv and watches every `.nix` file under `nix`.

It has `dx`, the command line of Dioxus, with `tailwindcss_4`, `wasm-opt` of binaryen and the
`wasm-bindgen` of `nix/flake/packages/wasm_bindgen_cli`, which bundle the website. It has `tw-lint` of
the flake input `tw-lint`, which runs the language server of Tailwind over the classes of every
`tw![...]` block and fails on a class that is not canonical or that conflicts with another.

It has the runner `playwright` of the flake input `playwright`, and names the browsers of the same
input in `PLAYWRIGHT_BROWSERS_PATH`, so the runner and its Chromium, Firefox and WebKit always
match and Playwright downloads nothing. `PLAYWRIGHT_MESA` names the Mesa of the nixpkgs those
browsers come from, because WebKit fails on the drivers of a host with a newer one. `NODE_PATH`
points at the modules of the runner, so the configuration of the suite imports `@playwright/test`
without an install.
