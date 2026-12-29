use crate::collision::unit::UnitReport;
use crate::grid::layout::GridLayout;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitCollisionQuery {
    pub grid_layout: GridLayout,
}

impl Layer for UnitCollisionQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitCollisionQuery {
    type Output = UnitReport;
}
