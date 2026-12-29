use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::icon::StatisticIcon;
use dioxus::prelude::{Asset};
use hotkey_editor_application::combat::AttackType;
use hotkey_editor_application::statistics::attack::AttackRange;
use hotkey_editor_application::statistics::attack::AttackSpeed;
use hotkey_editor_application::statistics::attack::AttackStatistics;
use hotkey_editor_application::statistics::damage::DamageRate;
use hotkey_editor_application::statistics::damage::DamageRange;

pub(super) struct CombatFigures {
    pub(super) icon_source: Asset,
    pub(super) icon_alternative: String,
    pub(super) damage: DamageRange,
    pub(super) range: AttackRange,
    pub(super) speed: AttackSpeed,
    pub(super) damage_rate: Option<DamageRate>,
    pub(super) attack_type: AttackType,
}

impl From<&AttackStatistics> for CombatFigures {
    fn from(attack: &AttackStatistics) -> Self {
        let attack_type = attack.attack_type();
        let icon = StatisticIcon::from(attack_type);
        let icon_source = icon.asset();
        let type_label = attack_type.to_string();
        let icon_alternative = format!("{type_label} attack icon");
        let damage = attack.damage_range();
        let range = attack.range();
        let speed = attack.speed();
        let damage_rate = attack.maybe_damage_rate();
        Self {
            icon_source,
            icon_alternative,
            damage,
            range,
            speed,
            damage_rate,
            attack_type,
        }
    }
}
