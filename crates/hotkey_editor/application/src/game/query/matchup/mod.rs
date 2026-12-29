use crate::combat::AttackType;
use crate::combat::DefenseType;
use crate::matchup::Matchup;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MatchupQuery {
    pub attack_type: AttackType,
    pub defense_type: DefenseType,
}

impl Layer for MatchupQuery {
    type Layer = ApplicationLayer;
}

impl Query for MatchupQuery {
    type Output = Matchup;
}
