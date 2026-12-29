use hotkey_editor_application::combat::AttackType;

pub(super) const ALL_ATTACK_TYPES: [AttackType; 7] = [
    AttackType::NormalAttack,
    AttackType::PierceAttack,
    AttackType::SiegeAttack,
    AttackType::MagicAttack,
    AttackType::ChaosAttack,
    AttackType::HeroAttack,
    AttackType::SpellAttack,
];
