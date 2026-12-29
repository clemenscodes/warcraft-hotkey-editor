use domain_driven_design_application::layer::{ApplicationLayer, Layer};

const STRENGTH_THRESHOLD: f32 = 1.05;
const WEAKNESS_THRESHOLD: f32 = 0.95;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum MatchupStrength {
    Strength,
    #[default]
    Balance,
    Weakness,
}

impl Layer for MatchupStrength {
    type Layer = ApplicationLayer;
}

impl MatchupStrength {
    pub fn inversion(&self) -> Self {
        match self {
            Self::Strength => Self::Weakness,
            Self::Balance => Self::Balance,
            Self::Weakness => Self::Strength,
        }
    }
}

impl From<f32> for MatchupStrength {
    fn from(damage_factor: f32) -> Self {
        if damage_factor > STRENGTH_THRESHOLD {
            Self::Strength
        } else if damage_factor < WEAKNESS_THRESHOLD {
            Self::Weakness
        } else {
            Self::Balance
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_factor_of_the_damage_decides_the_strength() {
        let damage_factors = [1.5, 0.5, 1.0];

        let strengths = damage_factors.map(MatchupStrength::from);

        let expectation = [
            MatchupStrength::Strength,
            MatchupStrength::Weakness,
            MatchupStrength::Balance,
        ];
        assert_eq!(strengths, expectation);
    }

    #[test]
    fn the_thresholds_themselves_are_a_balance() {
        let damage_factors = [1.05, 0.95];

        let strengths = damage_factors.map(MatchupStrength::from);

        assert_eq!(strengths, [MatchupStrength::Balance; 2]);
    }

    #[test]
    fn the_strength_of_the_attacker_is_the_weakness_of_the_defender() {
        let strengths = [
            MatchupStrength::Strength,
            MatchupStrength::Weakness,
            MatchupStrength::Balance,
        ];

        let inversions = strengths.map(|strength| strength.inversion());

        let expectation = [
            MatchupStrength::Weakness,
            MatchupStrength::Strength,
            MatchupStrength::Balance,
        ];
        assert_eq!(inversions, expectation);
    }
}
