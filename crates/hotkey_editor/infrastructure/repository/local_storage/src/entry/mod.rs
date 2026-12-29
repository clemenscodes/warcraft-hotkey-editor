use browser_application::storage::{
    EntryDeletion, EntryQuery, EntryReplacement, Storage, StorageError, store,
};
use browser_infrastructure_entry_store_deflate as deflate;
use browser_infrastructure_entry_store_local_storage as local_storage;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::query::SynchronousQueryHandler;
use std::fmt::Display;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum EntryNotation {
    PlainState,
    Compression,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct BrowserEntry {
    key: &'static str,
    notation: EntryNotation,
}

impl BrowserEntry {
    pub(crate) const fn new(key: &'static str, notation: EntryNotation) -> Self {
        Self { key, notation }
    }
}

impl BrowserEntry {
    pub(crate) fn load(&self) -> Option<String> {
        self.local_storage().and_then(|store| match self.notation {
            EntryNotation::PlainState => self.load_entry(store),
            EntryNotation::Compression => self.load_entry(deflate::EntryStore::from(store)),
        })
    }

    pub(crate) fn save(&self, text: &str) {
        self.local_storage()
            .into_iter()
            .for_each(|store| match self.notation {
                EntryNotation::PlainState => self.save_entry(store, text),
                EntryNotation::Compression => {
                    self.save_entry(deflate::EntryStore::from(store), text);
                }
            });
    }

    pub(crate) fn remove(&self) {
        self.local_storage().into_iter().for_each(|store| {
            let storage = Storage::from(store);
            let key = String::from(self.key);
            let deletion = EntryDeletion::from(key);
            self.resolve_value(storage.dispatch_command(deletion));
        });
    }

    fn local_storage(&self) -> Option<local_storage::EntryStore> {
        self.resolve_value(local_storage::EntryStore::try_from(()))
    }

    fn load_entry<Store>(&self, store: Store) -> Option<String>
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

    fn save_entry<Store>(&self, store: Store, text: &str)
    where
        Store: store::EntryStore,
        Store::EntryStoreError: Display,
    {
        let storage = Storage::from(store);
        let key = String::from(self.key);
        let text = String::from(text);
        let replacement = EntryReplacement::from((key, text));
        self.resolve_value(storage.dispatch_command(replacement));
    }

    fn resolve_value<Value, Error: Display>(&self, outcome: Result<Value, Error>) -> Option<Value> {
        match outcome {
            Ok(value) => Some(value),
            Err(error) => {
                self.report(&error);
                None
            }
        }
    }

    fn report<Error: Display>(&self, error: &Error) {
        let key = self.key;
        dioxus::logger::tracing::error!("localStorage entry {key}: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn an_entry_yields_the_text_it_was_given() {
        for notation in [EntryNotation::PlainState, EntryNotation::Compression] {
            let entry = BrowserEntry::new("entry.roundtrip", notation);

            entry.save("the text");

            assert_eq!(entry.load(), Some(String::from("the text")));
        }
    }

    #[wasm_bindgen_test]
    fn a_removed_entry_is_absent() {
        let entry = BrowserEntry::new("entry.removal", EntryNotation::PlainState);
        entry.save("the text");

        entry.remove();

        assert_eq!(entry.load(), None);
    }

    #[wasm_bindgen_test]
    fn a_text_that_is_not_compressed_reads_as_absent() {
        let plain_state_entry = BrowserEntry::new("entry.damage", EntryNotation::PlainState);
        plain_state_entry.save("no compressed text");

        let compressed_entry = BrowserEntry::new("entry.damage", EntryNotation::Compression);

        assert_eq!(compressed_entry.load(), None);
    }

    #[wasm_bindgen_test]
    fn a_text_beyond_the_capacity_leaves_the_entry_as_it_was() {
        let entry = BrowserEntry::new("entry.capacity", EntryNotation::PlainState);
        entry.save("the text");
        let raw_value = "x".repeat(20000000);

        entry.save(&raw_value);

        assert_eq!(entry.load(), Some(String::from("the text")));
    }
}
