use warcraft_core_statistics::ArmorFigure;
use super::model::DefenseStatsModel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::stat_icon::StatIcon;
use dioxus::prelude::{Asset};
use warcraft_core_combat::DefenseType;
use warcraft_core_statistics::EffectiveHitPoints;
use warcraft_core_statistics::Evasion;
use domain_driven_design_core::presentation::Presentation;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

pub(super) struct DefenseFigures {
    pub(super) icon_src: Asset,
    pub(super) icon_alt: String,
    pub(super) armor: ArmorFigure,
    pub(super) defense_type: DefenseType,
    pub(super) effective_hit_points: EffectiveHitPoints,
    pub(super) evasion: Evasion,
}

impl From<&DefenseStatsModel> for DefenseFigures {
    fn from(props: &DefenseStatsModel) -> Self {
        let armor = props.armor;
        let defense_type = props.defense_type;
        let effective_hit_points = props.effective_hit_points;
        let evasion = props.evasion;
        let defense_icon_kind = StatIcon::from(defense_type);
        let icon_src = defense_icon_kind.asset();
        let defense_label = defense_type.to_string();
        let icon_alt = format!("{defense_label} defense icon");
        Self {
            icon_src,
            icon_alt,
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
    type Model = DefenseStatsModel;
}
