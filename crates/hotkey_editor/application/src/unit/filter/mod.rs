use crate::race::Race;
use crate::unit::listing::UnitListing;
use crate::unit::mode::selection::ModeSelection;
use crate::unit::{RaceSelection, SearchField, UnitVisibility};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitFilter {
    pub race: Race,
    pub modes: ModeSelection,
    pub visibility: UnitVisibility,
    pub search_text: String,
    pub search_field: SearchField,
    pub search_races: RaceSelection,
}

impl Layer for UnitFilter {
    type Layer = ApplicationLayer;
}

impl Query for UnitFilter {
    type Output = UnitListing;
}
