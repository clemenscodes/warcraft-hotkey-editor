# browser_test

What a test in headless Chromium needs, as the attribute `check` of the `nix/default.nix` of a crate:
`environment` for its tests, `coverageEnvironment` and `tools` for its coverage on top. The environment names a font, since
Chromium ends a page that renders a text where the machine has no font. The dev shell exports
the same paths, so moon and the checks of the flake run the tests alike.

The coverage lets the linker accept unresolved symbols: a dependency that builds a `cdylib`, such as
`tracing-wasm`, has no profiler runtime, which only the test program defines. It builds without debug information, since
Chromium stops responding on a module of several hundred megabytes.

The runner ends Chromium as soon as the page prints its result, while the page still sends the profile of the
coverage. A test whose profile has several megabytes replaces `window.fetch` by a synchronous request, so the
page answers the runner only after the profile has arrived.
