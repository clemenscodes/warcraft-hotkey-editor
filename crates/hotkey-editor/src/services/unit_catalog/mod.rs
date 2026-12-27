pub mod context;

use dioxus::prelude::{Memo, ReadableExt};
use hotkey_editor_application::unit_catalog::filter::UnitFilterQuery;
use warcraft_api::UnitCatalogListing;
use warcraft_api::UnitRoster;

#[derive(Clone, Copy, PartialEq)]
pub struct UnitCatalogService {
    filter: Memo<UnitFilterQuery>,
    listing: Memo<UnitCatalogListing>,
    roster: Memo<UnitRoster>,
}

impl
    From<(
        Memo<UnitFilterQuery>,
        Memo<UnitCatalogListing>,
        Memo<UnitRoster>,
    )> for UnitCatalogService
{
    fn from(
        (filter, listing, roster): (
            Memo<UnitFilterQuery>,
            Memo<UnitCatalogListing>,
            Memo<UnitRoster>,
        ),
    ) -> Self {
        Self {
            filter,
            listing,
            roster,
        }
    }
}

impl UnitCatalogService {
    pub fn filter(&self) -> UnitFilterQuery {
        self.filter.read().clone()
    }

    pub fn listing(&self) -> UnitCatalogListing {
        self.listing.read().clone()
    }

    pub fn roster(&self) -> UnitRoster {
        self.roster.read().clone()
    }
}
