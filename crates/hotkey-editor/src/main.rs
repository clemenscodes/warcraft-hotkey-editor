use dioxus::prelude::LaunchBuilder;
use hotkey_editor::components::app::App;
use hotkey_editor::services::game_reference::try_load_reference;

fn main() {
    console_error_panic_hook::set_once();
    match try_load_reference() {
        Ok(game_reference) => LaunchBuilder::new()
            .with_context(game_reference)
            .launch(App),
        Err(error) => dioxus::logger::tracing::error!(%error, "the catalog is unreadable"),
    }
}
