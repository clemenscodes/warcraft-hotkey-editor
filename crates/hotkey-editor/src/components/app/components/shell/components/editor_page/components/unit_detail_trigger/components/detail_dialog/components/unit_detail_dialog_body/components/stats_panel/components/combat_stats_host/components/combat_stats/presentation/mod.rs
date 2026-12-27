use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::stat_icon::StatIcon;
use dioxus::prelude::{Asset};
use warcraft_core_combat::AttackType;
use warcraft_core_statistics::AttackRange;
use warcraft_core_statistics::AttackSpeed;
use warcraft_core_statistics::AttackStatistics;
use warcraft_core_statistics::DamageRate;
use warcraft_core_statistics::DamageRange;

pub(super) struct CombatFigures {
    pub(super) icon_src: Asset,
    pub(super) icon_alt: String,
    pub(super) damage: DamageRange,
    pub(super) range: AttackRange,
    pub(super) speed: AttackSpeed,
    pub(super) damage_per_second: Option<DamageRate>,
    pub(super) attack_type: AttackType,
}

impl From<&AttackStatistics> for CombatFigures {
    fn from(attack: &AttackStatistics) -> Self {
        let attack_type = attack.attack_type();
        let icon = StatIcon::from(attack_type);
        let icon_src = icon.asset();
        let type_label = attack_type.to_string();
        let icon_alt = format!("{type_label} attack icon");
        let damage = attack.damage_range();
        let range = attack.range();
        let speed = attack.speed();
        let damage_per_second = attack.maybe_damage_rate();
        Self {
            icon_src,
            icon_alt,
            damage,
            range,
            speed,
            damage_per_second,
            attack_type,
        }
    }
}
