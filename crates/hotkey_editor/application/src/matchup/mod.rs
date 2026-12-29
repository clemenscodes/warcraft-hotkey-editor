mod strength;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use strength::MatchupStrength;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Matchup {
    pub damage_factor: f32,
    pub strength: MatchupStrength,
}

impl Layer for Matchup {
    type Layer = ApplicationLayer;
}

impl ReadModel for Matchup {}
