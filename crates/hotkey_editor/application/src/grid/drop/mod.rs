use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DropDecision {
    Permission,
    Obstruction { ability_name: String },
}

impl Layer for DropDecision {
    type Layer = ApplicationLayer;
}

impl ReadModel for DropDecision {}
