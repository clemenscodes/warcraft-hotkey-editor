use crate::unit::UnitKind;
use crate::unit::listing::UnitEntry;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitGroup {
    pub kind: UnitKind,
    pub entries: Vec<UnitEntry>,
}

impl Layer for UnitGroup {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitGroup {}
