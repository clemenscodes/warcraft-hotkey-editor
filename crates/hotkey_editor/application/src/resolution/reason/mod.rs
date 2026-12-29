use crate::coordinate::Coordinate;
use crate::identity::ObjectIdentity;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MoveReason {
    Fight {
        anchor: SlotIdentity,
        carriers: Vec<ObjectIdentity>,
    },
    Spill {
        source: Coordinate,
    },
    Swap {
        counterpart: SlotIdentity,
    },
    GapPull {
        source: Coordinate,
    },
}

impl Layer for MoveReason {
    type Layer = ApplicationLayer;
}
