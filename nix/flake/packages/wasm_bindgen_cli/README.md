# wasm_bindgen_cli

The tools of `wasm-bindgen` at the version `Cargo.lock` names for the crate `wasm-bindgen`, because a
module of WebAssembly is bound only by the tools of the version that compiled it. The nixpkgs of the
flake has another one, so `nix/flake/overlays` replaces its `wasm-bindgen-cli` with this one.

`dx` of the dev shell and of the package `hotkey_editor_website` binds the website with it.
