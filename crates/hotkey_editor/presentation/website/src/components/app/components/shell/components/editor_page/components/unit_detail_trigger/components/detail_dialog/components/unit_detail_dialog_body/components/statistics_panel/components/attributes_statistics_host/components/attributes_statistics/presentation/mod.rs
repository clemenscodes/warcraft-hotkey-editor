use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::icon::StatisticIcon;
use dioxus::prelude::{Asset};
use hotkey_editor_application::statistics::hero::PrimaryAttribute;
use hotkey_editor_application::statistics::hero::AttributeStatistic;
use hotkey_editor_application::statistics::hero::HeroStatistics;

pub(super) struct AttributeFigures {
    pub(super) icon_source: Asset,
    pub(super) icon_alternative: String,
    pub(super) strength: AttributeStatistic,
    pub(super) strength_priority: bool,
    pub(super) agility: AttributeStatistic,
    pub(super) agility_priority: bool,
    pub(super) intelligence: AttributeStatistic,
    pub(super) intelligence_priority: bool,
}

impl From<&HeroStatistics> for AttributeFigures {
    fn from(hero: &HeroStatistics) -> Self {
        let primary_attribute = hero.primary_attribute();
        let icon = StatisticIcon::from(primary_attribute);
        let icon_source = icon.asset();
        let primary_label = primary_attribute.to_string();
        let icon_alternative = format!("{primary_label} primary attribute icon");
        let strength = hero.strength();
        let agility = hero.agility();
        let intelligence = hero.intelligence();
        let strength_priority = primary_attribute == PrimaryAttribute::Strength;
        let agility_priority = primary_attribute == PrimaryAttribute::Agility;
        let intelligence_priority = primary_attribute == PrimaryAttribute::Intelligence;
        Self {
            icon_source,
            icon_alternative,
            strength,
            strength_priority,
            agility,
            agility_priority,
            intelligence,
            intelligence_priority,
        }
    }
}
