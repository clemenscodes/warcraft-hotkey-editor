mod entry;
mod group;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use entry::UnitEntry;
pub use group::UnitGroup;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitListing {
    pub entries: Vec<UnitEntry>,
    pub groups: Vec<UnitGroup>,
}

impl Layer for UnitListing {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitListing {}
