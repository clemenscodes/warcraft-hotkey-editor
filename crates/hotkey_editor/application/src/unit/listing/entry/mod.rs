use crate::identity::ObjectIdentity;
use crate::unit::UnitKind;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct UnitEntry {
    pub identity: ObjectIdentity,
    pub kind: UnitKind,
}

impl Layer for UnitEntry {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitEntry {}
