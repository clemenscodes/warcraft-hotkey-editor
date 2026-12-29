use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdentityQuery {
    pub text: String,
}

impl Layer for IdentityQuery {
    type Layer = ApplicationLayer;
}

impl Query for IdentityQuery {
    type Output = Option<ObjectIdentity>;
}
