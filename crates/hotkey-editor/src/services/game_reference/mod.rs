use dioxus::prelude::{Signal, use_context, use_context_provider, use_signal};
use hotkey_editor_application::game_reference::GameReference;
use keybind_application::template::catalog::TemplateCatalog as _;
use std::convert::Infallible;
use warcraft_application::catalog_source::CatalogSource as _;
use warcraft_infrastructure_catalog_source_json::{CatalogSource, DocumentError};

pub fn try_load_reference() -> Result<GameReference, DocumentError> {
    let catalog = CatalogSource::from(()).try_read_catalog()?;
    let Ok::<_, Infallible>(templates) =
        keybind_infrastructure_template_catalog_memory::TemplateCatalog::from(())
            .try_read_templates();
    let default_text = templates.default_template().text();
    Ok(GameReference::from((catalog, default_text)))
}

pub(crate) fn use_game_reference() -> Signal<GameReference> {
    use_context()
}

pub(crate) fn use_game_reference_provider() -> Signal<GameReference> {
    let loaded_reference = use_context::<GameReference>();
    let game_reference = use_signal(|| loaded_reference);
    use_context_provider(|| game_reference)
}
