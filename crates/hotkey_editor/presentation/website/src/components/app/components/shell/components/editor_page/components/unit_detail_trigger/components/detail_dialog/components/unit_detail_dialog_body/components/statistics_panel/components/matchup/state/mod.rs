#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum MatchupStrength {
    #[default]
    Neutrality,
    Strength,
    Weakness,
}

impl From<warcraft_core_statistics::MatchupStrength> for MatchupStrength {
    fn from(strength: warcraft_core_statistics::MatchupStrength) -> Self {
        match strength {
            warcraft_core_statistics::MatchupStrength::Strength => Self::Strength,
            warcraft_core_statistics::MatchupStrength::Balance => Self::Neutrality,
            warcraft_core_statistics::MatchupStrength::Weakness => Self::Weakness,
        }
    }
}
