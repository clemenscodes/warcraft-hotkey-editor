use hotkey_editor_application::matchup;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum MatchupStrength {
    #[default]
    Neutrality,
    Strength,
    Weakness,
}

impl From<matchup::MatchupStrength> for MatchupStrength {
    fn from(strength: matchup::MatchupStrength) -> Self {
        match strength {
            matchup::MatchupStrength::Strength => Self::Strength,
            matchup::MatchupStrength::Balance => Self::Neutrality,
            matchup::MatchupStrength::Weakness => Self::Weakness,
        }
    }
}
