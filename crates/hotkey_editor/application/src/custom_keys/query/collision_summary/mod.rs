use crate::collision::CollisionSummary;
use crate::grid::layout::GridLayout;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CollisionSummaryQuery {
    pub grid_layout: GridLayout,
}

impl Layer for CollisionSummaryQuery {
    type Layer = ApplicationLayer;
}

impl Query for CollisionSummaryQuery {
    type Output = CollisionSummary;
}
