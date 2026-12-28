{
  binaryen,
  browserTest,
  cargo-nextest,
  deadnix,
  dioxus-cli,
  formatter,
  gates,
  git,
  jq,
  llvmPackages_22,
  mdbook,
  mkShellNoCC,
  moon,
  nil,
  nixfmt,
  nodejs_24,
  playwright-driver,
  playwright-test,
  pnpm,
  rust-formatter,
  rust-language-server,
  rustToolchain,
  shellcheck,
  statix,
  stdenv,
  tailwindcss_4,
  test-processes,
  twLint,
  typescript,
  wasm-bindgen-cli,
  webkitMesa,
}:
mkShellNoCC {
  name = "warcraft_hotkey_editor";

  packages = [
    rust-formatter
    rust-language-server
    binaryen
    cargo-nextest
    jq
    deadnix
    dioxus-cli
    formatter
    gates
    git
    llvmPackages_22.clang-unwrapped
    llvmPackages_22.llvm
    mdbook
    moon
    nil
    nixfmt
    nodejs_24
    playwright-test
    pnpm
    rustToolchain
    shellcheck
    statix
    stdenv.cc
    tailwindcss_4
    twLint
    typescript
    wasm-bindgen-cli
  ];

  RUSTFMT = "${rust-formatter}/bin/rustfmt";

  BROWSER_TEST_RUNNER = browserTest.environment.CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER;
  BROWSER_DRIVER = browserTest.environment.CHROMEDRIVER;
  BROWSER_CAPABILITIES = browserTest.environment.WASM_BINDGEN_TEST_WEBDRIVER_JSON;
  BROWSER_FONT_CONFIGURATION = browserTest.environment.FONTCONFIG_FILE;
  BROWSER_COVERAGE_ARCHIVER = browserTest.coverageEnvironment.AR_wasm32_unknown_unknown;
  BROWSER_COVERAGE_COMPILER_FLAGS = browserTest.coverageEnvironment.CFLAGS_wasm32_unknown_unknown;

  NATIVE_TEST_RUNNER = "${test-processes}/bin/test-processes";

  PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD = "1";
  PLAYWRIGHT_BROWSERS_PATH = "${playwright-driver.browsers}";
  PLAYWRIGHT_MESA = "${webkitMesa}";

  shellHook = ''
    export NODE_PATH="${playwright-test}/lib/node_modules''${NODE_PATH:+":$NODE_PATH"}"
    git config hook.commit_gate.event commit-msg
    git config hook.commit_gate.command "${gates}/bin/gates commit"
    moon sync > /dev/null
  '';
}
