use crate::identity::ObjectIdentity;
use crate::statistics::UnitStatistics;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitStatisticsQuery {
    pub unit_identity: ObjectIdentity,
    pub hero_level: u32,
}

impl Layer for UnitStatisticsQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitStatisticsQuery {
    type Output = Option<UnitStatistics>;
}
