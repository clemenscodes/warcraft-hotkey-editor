use hotkey_editor_application::combat::DefenseType;

pub(super) const DISPLAYED_DEFENSE_TYPES: [DefenseType; 7] = [
    DefenseType::LightArmor,
    DefenseType::MediumArmor,
    DefenseType::HeavyArmor,
    DefenseType::Fortification,
    DefenseType::HeroArmor,
    DefenseType::DivineArmor,
    DefenseType::Absence,
];
