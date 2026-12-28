# overlays

The overlay of nixpkgs that the flake applies beside `rust-overlay`. It adds `rust-formatter`, the
rustfmt of `nix/flake/packages/rustfmt`, which the dev shell and the check `rustfmt` run instead of
the rustfmt of the toolchain, and `test-processes`, the runner of the native end-to-end tests of
`nix/flake/packages/test_processes`.

It replaces `wasm-bindgen-cli` with the one of `nix/flake/packages/wasm_bindgen_cli`, the version
`Cargo.lock` names for the crate `wasm-bindgen`, which `dx` binds the website with.
