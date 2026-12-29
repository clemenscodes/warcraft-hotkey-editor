{
  chromedriver,
  chromium,
  dejavu_fonts,
  lib,
  llvmPackages_22,
  makeFontsConf,
  wasm-bindgen-cli,
  writeText,
}:
let
  testRunner = wasm-bindgen-cli.overrideAttrs (previous: {
    patches = (previous.patches or [ ]) ++ [
      ./no_tests_outcome.patch
      ./synchronous_profile.patch
    ];
    postPatch = (previous.postPatch or "") + ''
      server="$cargoDepsCopy/source-registry-0/tiny_http-0.12.0"
      chmod --recursive u+w "$server"
      patch --directory="$server" --strip=1 < ${./connection_queue.patch}
    '';
    doCheck = true;
    checkPhase = ''
      runHook preCheck
      rustc --edition 2018 --test "$server/src/util/task_pool.rs" -o "$TMPDIR/task_pool"
      timeout 20 "$TMPDIR/task_pool"
      runHook postCheck
    '';
  });
  capabilities = {
    "goog:chromeOptions" = {
      binary = lib.getExe chromium;
    };
  };
in
{
  inputs = [ ];
  tools = [ llvmPackages_22.clang-unwrapped ];
  environment = {
    CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
    CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER = lib.getExe' testRunner "wasm-bindgen-test-runner";
    CHROMEDRIVER = lib.getExe chromedriver;
    FONTCONFIG_FILE = makeFontsConf { fontDirectories = [ dejavu_fonts ]; };
    WASM_BINDGEN_TEST_TIMEOUT = "300";
    WASM_BINDGEN_TEST_WEBDRIVER_JSON = writeText "webdriver.json" (builtins.toJSON capabilities);
    WASM_BINDGEN_USE_BROWSER = "1";
  };
  coverageEnvironment = {
    AR_wasm32_unknown_unknown = lib.getExe' llvmPackages_22.llvm "llvm-ar";
    CARGO_PROFILE_DEV_DEBUG = "false";
    CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS = "-Cinstrument-coverage -Zno-profiler-runtime -Clink-args=--no-gc-sections -Clink-args=--unresolved-symbols=ignore-all --cfg=wasm_bindgen_unstable_test_coverage";
    CFLAGS_wasm32_unknown_unknown = "-resource-dir=${llvmPackages_22.clang}/resource-root";
    RUSTC_BOOTSTRAP = "1";
  };
}
