use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum AttackType {
    NormalAttack,
    PierceAttack,
    SiegeAttack,
    MagicAttack,
    ChaosAttack,
    HeroAttack,
    SpellAttack,
    #[default]
    UnknownType,
}

impl Layer for AttackType {
    type Layer = ApplicationLayer;
}

impl fmt::Display for AttackType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::NormalAttack => "Normal",
            Self::PierceAttack => "Piercing",
            Self::SiegeAttack => "Siege",
            Self::MagicAttack => "Magic",
            Self::ChaosAttack => "Chaos",
            Self::HeroAttack => "Hero",
            Self::SpellAttack => "Spells",
            Self::UnknownType => "Unknown",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn every_attack_type_reads_as_its_label() {
        let attack_types = [
            AttackType::NormalAttack,
            AttackType::PierceAttack,
            AttackType::SiegeAttack,
            AttackType::MagicAttack,
            AttackType::ChaosAttack,
            AttackType::HeroAttack,
            AttackType::SpellAttack,
            AttackType::UnknownType,
        ];

        let labels = attack_types.map(|attack_type| attack_type.to_string());

        assert_eq!(
            labels,
            [
                "Normal", "Piercing", "Siege", "Magic", "Chaos", "Hero", "Spells", "Unknown"
            ]
        );
    }
}
