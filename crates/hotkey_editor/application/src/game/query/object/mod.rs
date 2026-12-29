use crate::game::GameObject;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectQuery {
    pub object_identity: ObjectIdentity,
}

impl Layer for ObjectQuery {
    type Layer = ApplicationLayer;
}

impl Query for ObjectQuery {
    type Output = Option<GameObject>;
}
