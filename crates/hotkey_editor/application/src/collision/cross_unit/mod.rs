mod affected_unit;
mod position_group;
mod shared_slot;

pub use affected_unit::AffectedUnit;
pub use position_group::PositionGroup;
pub use shared_slot::SharedSlot;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CrossUnitReport {
    pub position_groups: Vec<PositionGroup>,
}

impl Layer for CrossUnitReport {
    type Layer = ApplicationLayer;
}

impl ReadModel for CrossUnitReport {}
