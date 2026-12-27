#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum MatchupStrength {
    #[default]
    Neutral,
    Strong,
    Weak,
}

impl From<warcraft_core_statistics::MatchupStrength> for MatchupStrength {
    fn from(strength: warcraft_core_statistics::MatchupStrength) -> Self {
        match strength {
            warcraft_core_statistics::MatchupStrength::Strength => Self::Strong,
            warcraft_core_statistics::MatchupStrength::Balance => Self::Neutral,
            warcraft_core_statistics::MatchupStrength::Weakness => Self::Weak,
        }
    }
}
