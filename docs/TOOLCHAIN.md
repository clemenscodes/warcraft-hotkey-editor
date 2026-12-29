# The toolchain

The dev shell of the flake contains every tool of the repository:

```
nix develop
```

No tool is installed outside it, and no task of moon reaches a tool the dev shell does not contain.

## Rust

`rust-toolchain.toml` pins the toolchain with `clippy`, `llvm-tools`, `rustfmt`, `rust-analyzer` and
`rust-src`, and its targets:

| Target | How it is built |
|---|---|
| `wasm32-unknown-unknown` | `dx build`, for the website |
| `x86_64-unknown-linux-gnu` | `cargo build`, for the tests |

Every crate with the attribute `compilationTargets` in its `nix/default.nix` is checked for the browser
with `cargo check`.

## The website

`dx`, the command line of Dioxus, bundles the website, `wasm-bindgen` binds it and `wasm-opt` makes it
small. `tailwindcss` builds the stylesheet, and `tw-lint` judges the classes. Playwright drives the
page in the browsers of the flake input `playwright`.

The profile `dev` optimizes every dependency fully except `dioxus-core`. Dioxus compares two templates
by address when the compiler merges equal functions, but this profile merges the functions of the
dependencies and not the templates of the website. The layout would then count as a new one on
every change of the page, and the page would forget the race, the mode and the unit. At
`opt-level = 1` no function of `dioxus-core` is merged, so Dioxus compares the templates by value. The
profile `release` merges both. Dioxus 0.8 compares templates by a hash of their content, so the setting
belongs to Dioxus 0.7 alone (issue 5274 of Dioxus).

## rustfmt

The rustfmt of the repository is the package `nix/flake/packages/rustfmt`: the rustfmt of the same
release with one patch that adds the option `assignment_rhs_break`. `rustfmt.toml` sets it to
`"SameLine"`, so no line ends right after an `=`, a `=>` or a `:`; each right-hand side starts on the
line of its token and breaks only inside itself.

The dev shell puts this rustfmt first on `PATH` and names it in `RUSTFMT`, so `rustfmt`, `cargo fmt`
and rust-analyzer all use it, and the gate `rustfmt` runs `cargo fmt --all --check` with it. A new
release of Rust needs a new hash of its source tarball in that package and a patch that applies.

## nextest

`.config/nextest.toml` ends every test after 20 seconds. Its default filter leaves out every
end-to-end crate. The profile `debug` fails fast and is what an agent runs; the profile `release` is
what `moon ci --downstream deep --include-relations` runs.
