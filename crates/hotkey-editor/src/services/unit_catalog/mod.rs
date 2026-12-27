pub mod context;

use dioxus::prelude::{Memo, ReadableExt};
use warcraft_application::unit::filter::UnitFilterBlueprint;
use warcraft_application::unit::listing::UnitListing;
use warcraft_application::unit::roster::UnitRoster;

#[derive(Clone, Copy, PartialEq)]
pub struct UnitCatalogService {
    filter: Memo<UnitFilterBlueprint>,
    listing: Memo<UnitListing>,
    roster: Memo<UnitRoster>,
}

impl
    From<(
        Memo<UnitFilterBlueprint>,
        Memo<UnitListing>,
        Memo<UnitRoster>,
    )> for UnitCatalogService
{
    fn from(
        (filter, listing, roster): (
            Memo<UnitFilterBlueprint>,
            Memo<UnitListing>,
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
    pub fn filter(&self) -> UnitFilterBlueprint {
        self.filter.read().clone()
    }

    pub fn listing(&self) -> UnitListing {
        self.listing.read().clone()
    }

    pub fn roster(&self) -> UnitRoster {
        self.roster.read().clone()
    }
}
