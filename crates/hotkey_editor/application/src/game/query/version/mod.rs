use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VersionQuery;

impl Layer for VersionQuery {
    type Layer = ApplicationLayer;
}

impl Query for VersionQuery {
    type Output = String;
}
