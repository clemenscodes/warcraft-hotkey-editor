{ inputs, ... }:
{
  systems = [ "x86_64-linux" ];

  perSystem =
    { system, ... }:
    let
      pkgs = import inputs.nixpkgs {
        inherit system;
        overlays = [
          inputs.rust-overlay.overlays.default
          (import ./overlays)
        ];
      };

      inherit (inputs) self;

      inherit (inputs.rust-harness-gates.packages.${system}) gates;

      rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ../../rust-toolchain.toml;

      craneLibrary = (inputs.crane.mkLib pkgs).overrideToolchain rustToolchain;

      crateSource = import ../lib/crate_source {
        inherit (pkgs) lib;
        inherit self;
      };

      cratePaths = import ../lib/crate_paths {
        inherit (pkgs) lib;
        inherit self;
      };

      crateDefinition =
        directory:
        let
          crate = import ../../${directory}/nix // {
            inherit directory;
          };
        in
        crate // { paths = cratePaths crate; };

      crates = map crateDefinition (
        pkgs.lib.filter (pkgs.lib.hasPrefix "crates/") (pkgs.lib.importTOML ../../Cargo.toml)
        .workspace.members
      );

      websiteCrate = crateDefinition "crates/hotkey_editor/presentation/website";

      formatter = pkgs.nixfmt-tree;

      packages = {
        hotkey_editor_website = pkgs.callPackage ./packages/hotkey_editor_website {
          inherit craneLibrary;
          inherit (websiteCrate) name;
          source = crateSource websiteCrate;
        };
      };

      devShells = {
        default = pkgs.callPackage ./devShells/warcraft_hotkey_editor {
          inherit formatter gates rustToolchain;
          browserTest = pkgs.callPackage ../lib/browser_test { };
          inherit (inputs.playwright.packages.${system}) playwright-test playwright-driver;
          twLint = inputs.tw-lint.packages.${system}.default;
          webkitMesa = inputs.playwright.inputs.nixpkgs.legacyPackages.${system}.mesa;
        };
      };

      checks = pkgs.callPackages ./checks {
        inherit
          craneLibrary
          crateSource
          crates
          gates
          self
          ;
        outputNames =
          map (name: "${name} package") (pkgs.lib.attrNames packages)
          ++ map (name: "${name} shell") (pkgs.lib.attrNames devShells)
          ++ [ "formatter formatter" ];
      };
    in
    {
      _module.args = { inherit pkgs; };

      inherit
        formatter
        packages
        devShells
        checks
        ;
    };
}
