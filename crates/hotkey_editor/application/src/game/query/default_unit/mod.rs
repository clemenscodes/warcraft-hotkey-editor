use crate::identity::ObjectIdentity;
use crate::race::Race;
use crate::unit::mode::selection::ModeSelection;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DefaultUnitQuery {
    pub race: Race,
    pub modes: ModeSelection,
}

impl Layer for DefaultUnitQuery {
    type Layer = ApplicationLayer;
}

impl Query for DefaultUnitQuery {
    type Output = Option<ObjectIdentity>;
}
