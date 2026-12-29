use crate::custom_keys::command::KeysCommand;
use crate::resolution::ResolutionPlan;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConflictResolution;

impl Layer for ConflictResolution {
    type Layer = ApplicationLayer;
}

impl KeysCommand for ConflictResolution {
    type Outcome = ResolutionPlan;
}
