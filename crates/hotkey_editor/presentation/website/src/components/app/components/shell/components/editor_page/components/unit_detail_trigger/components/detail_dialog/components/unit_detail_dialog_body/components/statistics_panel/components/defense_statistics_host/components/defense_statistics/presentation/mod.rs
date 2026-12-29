use hotkey_editor_application::statistics::ArmorFigure;
use super::model::DefenseStatisticsModel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::icon::StatisticIcon;
use dioxus::prelude::{Asset};
use hotkey_editor_application::combat::DefenseType;
use hotkey_editor_application::statistics::EffectiveHitPoints;
use hotkey_editor_application::statistics::Evasion;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) struct DefenseFigures {
    pub(super) icon_source: Asset,
    pub(super) icon_alternative: String,
    pub(super) armor: ArmorFigure,
    pub(super) defense_type: DefenseType,
    pub(super) effective_hit_points: EffectiveHitPoints,
    pub(super) evasion: Evasion,
}

impl From<&DefenseStatisticsModel> for DefenseFigures {
    fn from(props: &DefenseStatisticsModel) -> Self {
        let armor = props.armor;
        let defense_type = props.defense_type;
        let effective_hit_points = props.effective_hit_points;
        let evasion = props.evasion;
        let defense_icon_kind = StatisticIcon::from(defense_type);
        let icon_source = defense_icon_kind.asset();
        let defense_label = defense_type.to_string();
        let icon_alternative = format!("{defense_label} defense icon");
        Self {
            icon_source,
            icon_alternative,
            armor,
            defense_type,
            effective_hit_points,
            evasion,
        }
    }
}

impl Layer for DefenseFigures {
    type Layer = PresentationLayer;
}

impl Presentation for DefenseFigures {
    type Model = DefenseStatisticsModel;
}
