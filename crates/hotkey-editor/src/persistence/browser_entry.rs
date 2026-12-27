#[cfg(target_arch = "wasm32")]
use browser_application::storage::{
    EntryDeletion, EntryQuery, EntryReplacement, Storage, StorageError, store,
};
#[cfg(target_arch = "wasm32")]
use browser_infrastructure_entry_store_deflate as deflate;
#[cfg(target_arch = "wasm32")]
use browser_infrastructure_entry_store_local_storage as local_storage;
#[cfg(target_arch = "wasm32")]
use domain_driven_design_core::command::SynchronousCommandHandler;
#[cfg(target_arch = "wasm32")]
use domain_driven_design_core::query::SynchronousQueryHandler;
#[cfg(target_arch = "wasm32")]
use std::fmt::Display;

/// Whether the text of an entry is written as it is or compressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum EntryNotation {
    Plain,
    Compressed,
}

/// One entry of localStorage under its own key. A store that fails is reported
/// on the console and reads like an absent entry, so the editor still starts in
/// a browser that forbids localStorage. A native build has no browser, hence no
/// entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct BrowserEntry {
    key: &'static str,
    notation: EntryNotation,
}

impl BrowserEntry {
    pub(super) const fn new(key: &'static str, notation: EntryNotation) -> Self {
        Self { key, notation }
    }
}

#[cfg(target_arch = "wasm32")]
impl BrowserEntry {
    pub(super) fn load(&self) -> Option<String> {
        let store = self.local_storage()?;
        match self.notation {
            EntryNotation::Plain => self.load_from(store),
            EntryNotation::Compressed => self.load_from(deflate::EntryStore::from(store)),
        }
    }

    pub(super) fn save(&self, text: &str) {
        let Some(store) = self.local_storage() else {
            return;
        };
        match self.notation {
            EntryNotation::Plain => self.save_to(store, text),
            EntryNotation::Compressed => self.save_to(deflate::EntryStore::from(store), text),
        }
    }

    pub(super) fn remove(&self) {
        let Some(store) = self.local_storage() else {
            return;
        };
        let storage = Storage::from(store);
        let key = String::from(self.key);
        let deletion = EntryDeletion::from(key);
        if let Err(error) = storage.dispatch_command(deletion) {
            self.report(&error);
        }
    }

    fn local_storage(&self) -> Option<local_storage::EntryStore> {
        match local_storage::EntryStore::try_from(()) {
            Ok(store) => Some(store),
            Err(error) => {
                self.report(&error);
                None
            }
        }
    }

    fn load_from<Store>(&self, store: Store) -> Option<String>
    where
        Store: store::EntryStore,
        Store::EntryStoreError: Display,
    {
        let storage = Storage::from(store);
        let key = String::from(self.key);
        let query = EntryQuery::from(key);
        match storage.resolve_query(query) {
            Ok(text) => Some(text),
            Err(StorageError::EntryAbsence { .. }) => None,
            Err(StorageError::EntryStore { error }) => {
                self.report(&error);
                None
            }
        }
    }

    fn save_to<Store>(&self, store: Store, text: &str)
    where
        Store: store::EntryStore,
        Store::EntryStoreError: Display,
    {
        let storage = Storage::from(store);
        let key = String::from(self.key);
        let text = String::from(text);
        let replacement = EntryReplacement::from((key, text));
        if let Err(error) = storage.dispatch_command(replacement) {
            self.report(&error);
        }
    }

    fn report<Error: Display>(&self, error: &Error) {
        let key = self.key;
        dioxus::logger::tracing::error!("localStorage entry {key}: {error}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl BrowserEntry {
    pub(super) fn load(&self) -> Option<String> {
        None
    }

    pub(super) fn save(&self, _text: &str) {}

    pub(super) fn remove(&self) {}
}
