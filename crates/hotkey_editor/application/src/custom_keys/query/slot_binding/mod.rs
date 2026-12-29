mod binding;

use crate::identity::ObjectIdentity;
pub use binding::SlotBinding;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotBindingQuery {
    pub section: ObjectIdentity,
}

impl Layer for SlotBindingQuery {
    type Layer = ApplicationLayer;
}

impl Query for SlotBindingQuery {
    type Output = Option<SlotBinding>;
}
