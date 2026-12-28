use warcraft_core_combat::DefenseType;

pub(super) const DISPLAYED_DEFENSE_TYPES: [DefenseType; 7] = [
    DefenseType::LightArmor,
    DefenseType::MediumArmor,
    DefenseType::HeavyArmor,
    DefenseType::Fortification,
    DefenseType::HeroArmor,
    DefenseType::DivineArmor,
    DefenseType::Absence,
];
