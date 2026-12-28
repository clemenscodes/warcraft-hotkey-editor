{
  name = "hotkey_editor_presentation_website";
  check = import ../../../../../nix/lib/browser_test;
  compilationTargets = {
    browser = "wasm32-unknown-unknown";
  };
  compilationPaths = [
    "crates/hotkey_editor/presentation/website/Dioxus.toml"
    "crates/hotkey_editor/presentation/website/assets"
    "crates/hotkey_editor/presentation/website/public"
    "crates/hotkey_editor/presentation/website/tailwind.css"
  ];
}
