use crate::collision::unit::HotkeyCollision;
use crate::collision::unit::PositionCollision;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitConflict {
    pub unit_identity: ObjectIdentity,
    pub position_collisions: Vec<PositionCollision>,
    pub hotkey_collisions: Vec<HotkeyCollision>,
}

impl Layer for UnitConflict {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitConflict {}
