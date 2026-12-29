mod planned_move;
mod reason;
mod unresolved_slot;

pub use planned_move::PlannedMove;
pub use reason::MoveReason;
pub use unresolved_slot::UnresolvedSlot;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ResolutionPlan {
    pub moves: Vec<PlannedMove>,
    pub unresolved_slots: Vec<UnresolvedSlot>,
}

impl Layer for ResolutionPlan {
    type Layer = ApplicationLayer;
}

impl ReadModel for ResolutionPlan {}
