use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum WeaponType {
    NormalWeapon,
    InstantWeapon,
    Artillery,
    ArtilleryLine,
    Missile,
    MissileSplash,
    MissileBounce,
    MissileLine,
    Absence,
    #[default]
    UnknownType,
}

impl Layer for WeaponType {
    type Layer = ApplicationLayer;
}

impl WeaponType {
    pub fn targets_ground(&self) -> bool {
        matches!(self, Self::Artillery | Self::ArtilleryLine)
    }
}

impl fmt::Display for WeaponType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::NormalWeapon => "Normal",
            Self::InstantWeapon => "Instant",
            Self::Artillery => "Artillery (Targets Ground)",
            Self::ArtilleryLine => "Artillery (Line)",
            Self::Missile => "Missile",
            Self::MissileSplash => "Missile (Splash)",
            Self::MissileBounce => "Missile (Bounce)",
            Self::MissileLine => "Missile (Line)",
            Self::Absence => "None",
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
    fn every_weapon_type_reads_as_its_label() {
        let weapon_types = [
            WeaponType::NormalWeapon,
            WeaponType::InstantWeapon,
            WeaponType::Artillery,
            WeaponType::ArtilleryLine,
            WeaponType::Missile,
            WeaponType::MissileSplash,
            WeaponType::MissileBounce,
            WeaponType::MissileLine,
            WeaponType::Absence,
            WeaponType::UnknownType,
        ];

        let labels = weapon_types.map(|weapon_type| weapon_type.to_string());

        assert_eq!(
            labels,
            [
                "Normal",
                "Instant",
                "Artillery (Targets Ground)",
                "Artillery (Line)",
                "Missile",
                "Missile (Splash)",
                "Missile (Bounce)",
                "Missile (Line)",
                "None",
                "Unknown"
            ]
        );
    }

    #[test]
    fn only_artillery_targets_the_ground() {
        let weapon_types = [
            WeaponType::Artillery,
            WeaponType::ArtilleryLine,
            WeaponType::Missile,
            WeaponType::NormalWeapon,
        ];

        let targets = weapon_types.map(|weapon_type| weapon_type.targets_ground());

        assert_eq!(targets, [true, true, false, false]);
    }
}
