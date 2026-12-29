use crate::entry::BrowserEntry;
use crate::entry::EntryNotation;
use hotkey_editor_application::grid::layout::GridLayout;

const GRID_LAYOUT_STORAGE: BrowserEntry = BrowserEntry::new(
    "warcraft-hotkey-editor.grid-layout",
    EntryNotation::PlainState,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GridLayoutPersistence;

impl GridLayoutPersistence {
    pub fn load() -> Option<GridLayout> {
        let raw_value = GRID_LAYOUT_STORAGE.load()?;
        match raw_value.parse::<GridLayout>() {
            Ok(layout) => Some(layout),
            Err(error) => {
                dioxus::logger::tracing::error!("stored grid layout: {error}");
                None
            }
        }
    }

    pub fn save(layout: GridLayout) {
        let contents = layout.to_string();
        GRID_LAYOUT_STORAGE.save(&contents);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn a_text_that_is_no_layout_reads_as_absent() {
        GRID_LAYOUT_STORAGE.save("no layout");

        assert_eq!(GridLayoutPersistence::load(), None);
    }

    #[wasm_bindgen_test]
    fn an_absent_text_is_no_layout() {
        GRID_LAYOUT_STORAGE.remove();

        assert_eq!(GridLayoutPersistence::load(), None);
    }
}
