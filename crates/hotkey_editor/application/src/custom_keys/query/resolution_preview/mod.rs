use crate::resolution::ResolutionPlan;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResolutionPreviewQuery;

impl Layer for ResolutionPreviewQuery {
    type Layer = ApplicationLayer;
}

impl Query for ResolutionPreviewQuery {
    type Output = ResolutionPlan;
}
