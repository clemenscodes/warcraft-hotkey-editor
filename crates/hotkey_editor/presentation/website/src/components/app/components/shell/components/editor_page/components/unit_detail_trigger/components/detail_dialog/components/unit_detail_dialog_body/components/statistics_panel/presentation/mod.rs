use super::model::StatisticsPanelModel;
use crate::services::editor::model::use_editor_model;
use crate::services::editor::state::context::use_editor_state;
use dioxus::prelude::ReadableExt;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::combat::DefenseType;
use hotkey_editor_application::game::query::unit::UnitStatisticsQuery;
use hotkey_editor_application::statistics::ArmorFigure;
use hotkey_editor_application::statistics::EffectiveHitPoints;
use hotkey_editor_application::statistics::Evasion;
use hotkey_editor_application::statistics::HitPoints;
use hotkey_editor_application::statistics::Mana;
use hotkey_editor_application::statistics::attack::AttackStatistics;
use hotkey_editor_application::statistics::hero::HeroStatistics;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;
use hotkey_editor_application::statistics::regeneration::ManaRegeneration;

pub(super) struct StatisticsPanelPresentation {
    pub(super) hit_points: HitPoints,
    pub(super) hit_points_regeneration: HitPointRegeneration,
    pub(super) mana: Mana,
    pub(super) mana_regeneration: ManaRegeneration,
    pub(super) attack: Option<AttackStatistics>,
    pub(super) armor: ArmorFigure,
    pub(super) defense_type: DefenseType,
    pub(super) effective_hit_points: EffectiveHitPoints,
    pub(super) evasion: Evasion,
    pub(super) hero: Option<HeroStatistics>,
}

pub(super) fn use_statistics_panel(props: &StatisticsPanelModel) -> StatisticsPanelPresentation {
    let selected_hero_level = use_editor_state().selected_hero_level();
    let hero_level = if props.has_hero_attributes {
        selected_hero_level()
    } else {
        1
    };
    let game_guide = use_editor_model().read().game_guide();
    let statistics = game_guide.resolve_query(UnitStatisticsQuery {
        unit_identity: props.unit_identity,
        hero_level,
    });
    let statistics = statistics.expect("the panel belongs to a unit of the catalog");
    StatisticsPanelPresentation {
        hit_points: statistics.hit_points,
        hit_points_regeneration: statistics.hit_point_regeneration,
        mana: statistics.mana,
        mana_regeneration: statistics.mana_regeneration,
        attack: statistics.attack,
        armor: statistics.armor,
        defense_type: statistics.defense_type,
        effective_hit_points: statistics.effective_hit_points,
        evasion: statistics.evasion,
        hero: statistics.hero,
    }
}

impl Layer for StatisticsPanelPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for StatisticsPanelPresentation {
    type Model = StatisticsPanelModel;
}
