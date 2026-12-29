pub mod context;

use dioxus::prelude::{Memo, ReadableExt};
use hotkey_editor_application::unit::UnitFilter;
use hotkey_editor_application::unit::listing::{UnitEntry, UnitListing};

#[derive(Clone, Copy, PartialEq)]
pub struct UnitCatalogService {
    filter: Memo<UnitFilter>,
    listing: Memo<UnitListing>,
    roster: Memo<Vec<UnitEntry>>,
}

impl From<(Memo<UnitFilter>, Memo<UnitListing>, Memo<Vec<UnitEntry>>)> for UnitCatalogService {
    fn from(
        (filter, listing, roster): (Memo<UnitFilter>, Memo<UnitListing>, Memo<Vec<UnitEntry>>),
    ) -> Self {
        Self {
            filter,
            listing,
            roster,
        }
    }
}

impl UnitCatalogService {
    pub fn listing(&self) -> UnitListing {
        self.listing.read().clone()
    }

    pub fn roster(&self) -> Vec<UnitEntry> {
        self.roster.read().clone()
    }
}
