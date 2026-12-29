use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum DefenseType {
    LightArmor,
    MediumArmor,
    HeavyArmor,
    Fortification,
    NormalArmor,
    HeroArmor,
    DivineArmor,
    #[default]
    Absence,
}

impl Layer for DefenseType {
    type Layer = ApplicationLayer;
}

impl fmt::Display for DefenseType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::LightArmor => "Light",
            Self::MediumArmor => "Medium",
            Self::HeavyArmor => "Heavy",
            Self::Fortification => "Fortified",
            Self::NormalArmor => "Normal",
            Self::HeroArmor => "Hero",
            Self::DivineArmor => "Divine",
            Self::Absence => "Unarmored",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn every_defense_type_reads_as_its_label() {
        let defense_types = [
            DefenseType::LightArmor,
            DefenseType::MediumArmor,
            DefenseType::HeavyArmor,
            DefenseType::Fortification,
            DefenseType::NormalArmor,
            DefenseType::HeroArmor,
            DefenseType::DivineArmor,
            DefenseType::Absence,
        ];

        let labels = defense_types.map(|defense_type| defense_type.to_string());

        assert_eq!(
            labels,
            [
                "Light",
                "Medium",
                "Heavy",
                "Fortified",
                "Normal",
                "Hero",
                "Divine",
                "Unarmored"
            ]
        );
    }
}
