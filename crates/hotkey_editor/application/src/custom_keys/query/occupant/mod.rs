use crate::coordinate::Coordinate;
use crate::grid::GridBehavior;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OccupantQuery {
    pub slot_identities: Arc<[SlotIdentity]>,
    pub grid_behavior: GridBehavior,
    pub coordinate: Coordinate,
}

impl Layer for OccupantQuery {
    type Layer = ApplicationLayer;
}

impl Query for OccupantQuery {
    type Output = Option<SlotIdentity>;
}
