{
  name = "hotkey_editor_infrastructure_repository_local_storage";
  check = import ../../../../../../nix/lib/browser_test;
  compilationTargets = {
    browser = "wasm32-unknown-unknown";
  };
}
