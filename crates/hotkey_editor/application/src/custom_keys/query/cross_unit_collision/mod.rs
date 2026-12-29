use crate::collision::cross_unit::CrossUnitReport;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CrossUnitCollisionQuery;

impl Layer for CrossUnitCollisionQuery {
    type Layer = ApplicationLayer;
}

impl Query for CrossUnitCollisionQuery {
    type Output = CrossUnitReport;
}
