{
  binaryen,
  craneLibrary,
  dioxus-cli,
  name,
  source,
  tailwindcss_4,
  wasm-bindgen-cli,
}:
let
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
  setting = {
    inherit (workspace) version;
    pname = "hotkey_editor_website";
    src = source;
    strictDeps = true;
    doCheck = false;
    cargoExtraArgs = "--package ${name}";
    env = {
      CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
    };
    nativeBuildInputs = [
      binaryen
      dioxus-cli
      tailwindcss_4
      wasm-bindgen-cli
    ];
  };
in
craneLibrary.mkCargoDerivation (
  setting
  // {
    cargoArtifacts = craneLibrary.buildDepsOnly setting;
    doInstallCargoArtifacts = false;
    buildPhaseCargoCommand = ''
      website=crates/hotkey_editor/presentation/website
      tailwindcss --input "$website/tailwind.css" --output "$website/assets/tailwind.css" --minify
      dx build --release --platform web --offline --package ${name}
    '';
    installPhaseCommand = ''
      mkdir --parents "$out"
      cp --recursive target/dx/hotkey_editor_website/release/web/public/. "$out"
      touch "$out/.nojekyll"
      cp "$out/index.html" "$out/404.html"
    '';
  }
)
