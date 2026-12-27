pub mod context;
pub mod queries;

use dioxus::prelude::{Memo, ReadableExt};
use queries::unit_filter_query::UnitFilterQuery;
use warcraft_api::UnitCatalogListing;
use warcraft_api::UnitRoster;

#[derive(Clone, Copy, PartialEq)]
pub struct UnitCatalogService {
    filter: Memo<UnitFilterQuery>,
    listing: Memo<UnitCatalogListing>,
    roster: Memo<UnitRoster>,
}

impl UnitCatalogService {
    pub(crate) fn new(
        filter: Memo<UnitFilterQuery>,
        listing: Memo<UnitCatalogListing>,
        roster: Memo<UnitRoster>,
    ) -> Self {
        Self {
            filter,
            listing,
            roster,
        }
    }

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
