use crate::persistence::browser_entry::BrowserEntry;
use crate::persistence::browser_entry::EntryNotation;
use warcraft_keybinds::GridLayout;

const GRID_LAYOUT_STORAGE: BrowserEntry =
    BrowserEntry::new("warcraft-hotkey-editor.grid-layout", EntryNotation::Plain);

/// The chosen grid layout, under its own key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct GridLayoutPersistence;

impl GridLayoutPersistence {
    pub(crate) fn load() -> Option<GridLayout> {
        let raw_value = GRID_LAYOUT_STORAGE.load()?;
        GridLayout::try_from(raw_value.as_str()).ok()
    }

    pub(crate) fn save(layout: GridLayout) {
        let contents = layout.to_storage_string();
        GRID_LAYOUT_STORAGE.save(&contents);
    }

    pub(crate) fn remove() {
        GRID_LAYOUT_STORAGE.remove();
    }
}
