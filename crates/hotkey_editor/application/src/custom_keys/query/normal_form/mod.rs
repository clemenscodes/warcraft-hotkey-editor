use crate::custom_keys::KeysText;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NormalFormQuery;

impl Layer for NormalFormQuery {
    type Layer = ApplicationLayer;
}

impl Query for NormalFormQuery {
    type Output = KeysText;
}
