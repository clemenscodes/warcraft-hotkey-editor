mod target;

use crate::command_card::GridRole;
use crate::identity::ObjectIdentity;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
pub use target::OverrideTarget;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OverrideTargetQuery {
    pub unit_identity: ObjectIdentity,
    pub selected_slot: Option<SlotIdentity>,
    pub grid_role: GridRole,
}

impl Layer for OverrideTargetQuery {
    type Layer = ApplicationLayer;
}

impl Query for OverrideTargetQuery {
    type Output = OverrideTarget;
}
