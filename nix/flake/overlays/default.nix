final: _previous: {
  test-processes = final.callPackage ../packages/test_processes { };

  rust-formatter = final.callPackage ../packages/rustfmt { };

  rust-language-server = final.callPackage ../packages/rust_analyzer {
    nixpkgs-rust-analyzer = final.rust-analyzer-unwrapped;
  };

  wasm-bindgen-cli = final.callPackage ../packages/wasm_bindgen_cli { };
}
