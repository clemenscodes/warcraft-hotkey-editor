use dioxus::prelude::{Asset, asset, manganis};
use warcraft_core_combat::AttackType;
use warcraft_core_combat::DefenseType;
use warcraft_core_unit::PrimaryAttribute;

const ICON_STRENGTH: Asset = asset!("/assets/webui/infocard/infocard-heroattributes-str.png");
const ICON_AGILITY: Asset = asset!("/assets/webui/infocard/infocard-heroattributes-agi.png");
const ICON_INTELLIGENCE: Asset = asset!("/assets/webui/infocard/infocard-heroattributes-int.png");
const ICON_ATTACK_MELEE: Asset = asset!("/assets/webui/infocard/infocard-neutral-attack-melee.png");

const ICON_PIERCE_ATTACK: Asset =
    asset!("/assets/webui/infocard/infocard-neutral-attack-piercing.png");

const ICON_ATTACK_SIEGE: Asset = asset!("/assets/webui/infocard/infocard-neutral-attack-siege.png");
const ICON_ATTACK_MAGIC: Asset = asset!("/assets/webui/infocard/infocard-neutral-attack-magic.png");
const ICON_ATTACK_CHAOS: Asset = asset!("/assets/webui/infocard/infocard-neutral-attack-chaos.png");
const ICON_ATTACK_HERO: Asset = asset!("/assets/webui/infocard/infocard-neutral-attack-hero.png");
const ICON_ARMOR_SMALL: Asset = asset!("/assets/webui/infocard/infocard-neutral-armor-small.png");
const ICON_ARMOR_MEDIUM: Asset = asset!("/assets/webui/infocard/infocard-neutral-armor-medium.png");
const ICON_ARMOR_LARGE: Asset = asset!("/assets/webui/infocard/infocard-neutral-armor-large.png");

const ICON_FORTRESS_ARMOR: Asset =
    asset!("/assets/webui/infocard/infocard-neutral-armor-fortified.png");

const ICON_BARE_ARMOR: Asset =
    asset!("/assets/webui/infocard/infocard-neutral-armor-unarmored.png");

const ICON_ARMOR_HERO: Asset = asset!("/assets/webui/infocard/infocard-armor-hero.png");

#[derive(Clone, Copy)]
pub struct StatIcon {
    asset: Asset,
}

impl From<Asset> for StatIcon {
    fn from(asset: Asset) -> Self {
        Self { asset }
    }
}

impl StatIcon {
    pub fn asset(&self) -> Asset {
        self.asset
    }
}

impl From<AttackType> for StatIcon {
    fn from(attack_type: AttackType) -> Self {
        let icon = match attack_type {
            AttackType::NormalAttack => ICON_ATTACK_MELEE,
            AttackType::PierceAttack => ICON_PIERCE_ATTACK,
            AttackType::SiegeAttack => ICON_ATTACK_SIEGE,
            AttackType::MagicAttack | AttackType::SpellAttack => ICON_ATTACK_MAGIC,
            AttackType::ChaosAttack => ICON_ATTACK_CHAOS,
            AttackType::HeroAttack => ICON_ATTACK_HERO,
            AttackType::UnknownType => ICON_ATTACK_MELEE,
        };
        Self::from(icon)
    }
}

impl From<DefenseType> for StatIcon {
    fn from(defense_type: DefenseType) -> Self {
        let icon = match defense_type {
            DefenseType::LightArmor => ICON_ARMOR_SMALL,
            DefenseType::MediumArmor | DefenseType::NormalArmor => ICON_ARMOR_MEDIUM,
            DefenseType::HeavyArmor => ICON_ARMOR_LARGE,
            DefenseType::Fortification => ICON_FORTRESS_ARMOR,
            DefenseType::HeroArmor | DefenseType::DivineArmor => ICON_ARMOR_HERO,
            DefenseType::Absence => ICON_BARE_ARMOR,
        };
        Self::from(icon)
    }
}

impl From<PrimaryAttribute> for StatIcon {
    fn from(primary: PrimaryAttribute) -> Self {
        let icon = match primary {
            PrimaryAttribute::Strength => ICON_STRENGTH,
            PrimaryAttribute::Agility => ICON_AGILITY,
            PrimaryAttribute::Intelligence => ICON_INTELLIGENCE,
        };
        Self::from(icon)
    }
}
