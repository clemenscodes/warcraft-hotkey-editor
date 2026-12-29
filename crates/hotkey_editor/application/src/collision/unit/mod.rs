mod conflict;
mod hotkey;
mod position;

pub use conflict::UnitConflict;
pub use hotkey::HotkeyCollision;
pub use position::PositionCollision;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitReport {
    pub conflicts: Vec<UnitConflict>,
}

impl Layer for UnitReport {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitReport {}
