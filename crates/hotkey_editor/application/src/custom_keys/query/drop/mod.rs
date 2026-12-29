use crate::coordinate::Coordinate;
use crate::grid::DropDecision;
use crate::grid::GridBehavior;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DropQuery {
    pub slot_identities: Arc<[SlotIdentity]>,
    pub grid_behavior: GridBehavior,
    pub source: Coordinate,
    pub target: Coordinate,
}

impl Layer for DropQuery {
    type Layer = ApplicationLayer;
}

impl Query for DropQuery {
    type Output = DropDecision;
}
