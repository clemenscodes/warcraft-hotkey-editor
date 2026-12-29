# browser_test

What a test in headless Chromium needs, as the attribute `check` of the `nix/default.nix` of a crate:
`environment` for its tests, `coverageEnvironment` and `tools` for its coverage on top. The environment names a font, since
Chromium ends a page that renders a text where the machine has no font. The dev shell exports
the same paths, so moon and the checks of the flake run the tests alike.

The coverage lets the linker accept unresolved symbols: a dependency that builds a `cdylib`, such as
`tracing-wasm`, has no profiler runtime, which only the test program defines. It builds without debug information, since
Chromium stops responding on a module of several hundred megabytes.

The runner of wasm-bindgen reads the page at short intervals and ends Chromium once it finds the result of
the tests. The page prints that result before it sends the profile of the coverage, so a runner without
a patch cuts off a large profile now and then, and `llvm-profdata` refuses it with `file header is corrupt`.
`synchronous_profile.patch` makes the page send its profile in a synchronous request, so the page answers
the runner only after the profile has arrived. No test replaces `window.fetch` for this.

`no_tests_outcome.patch` gives the runner the option `--no-tests`, with the name and the values it has in
nextest. With `--no-tests=fail`, a run without a test to run ends with an error that names its filter, so a
gate that runs one test by its name fails once the test has another name. The default is `pass`, since
Cargo starts the runner once for every test program with the same filter, and a program without a match is
normal there. A call with the option therefore names its one program, as the arguments
`--lib -- --no-tests=fail <filter>` do.

`connection_queue.patch` corrects the server of the runner, the crate `tiny_http`. Chromium opens several
connections at once, and the server gives each a thread. Under load it counts a thread as free that
already has a connection but has not started yet, so the next connection waits until another one closes,
and the page of the tests loads only after minutes. With the patch the server counts the waiting
connections as well and starts a thread for each that has none. The patch brings a test with it, which the
build of the runner runs.

A new version of wasm-bindgen needs patches that still apply. `connection_queue.patch` applies to the
version of `tiny_http` that `default.nix` names.
