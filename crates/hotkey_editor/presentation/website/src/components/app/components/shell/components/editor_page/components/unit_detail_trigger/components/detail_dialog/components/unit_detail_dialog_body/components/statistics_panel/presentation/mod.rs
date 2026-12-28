use super::model::StatisticsPanelModel;
use crate::services::editor_state::context::use_editor_state;
use crate::services::game_reference::use_game_reference;
use dioxus::prelude::ReadableExt;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use warcraft_core_combat::DefenseType;
use warcraft_core_statistics::ArmorFigure;
use warcraft_core_statistics::AttackStatistics;
use warcraft_core_statistics::EffectiveHitPoints;
use warcraft_core_statistics::Evasion;
use warcraft_core_statistics::HeroStatistics;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;
use warcraft_core_statistics::Mana;
use warcraft_core_statistics::ManaRegeneration;
use warcraft_core_statistics::UnitStatistics;
use warcraft_core_statistics::UnitStatisticsBlueprint;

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
    let unit_combat = props.combat;
    let hero_attributes = props.hero_attributes;
    let selected_hero_level = use_editor_state().selected_hero_level();
    let evasion = props.evasion;
    let current_level = if hero_attributes.is_some() {
        selected_hero_level()
    } else {
        1
    };
    let game_reference = use_game_reference();
    let gameplay_constants = *game_reference.read().catalog().gameplay_constants();
    let statistics = UnitStatistics::from(UnitStatisticsBlueprint {
        combat: unit_combat,
        hero_attributes,
        hero_level: current_level,
        evasion,
        gameplay_constants,
    });
    let hit_points = statistics.hit_points();
    let hit_points_regeneration = statistics.hit_point_regeneration();
    let mana = statistics.mana();
    let mana_regeneration = statistics.mana_regeneration();
    let armor = statistics.armor();
    let defense_type = statistics.defense_type();
    let effective_hit_points = statistics.effective_hit_points();
    let resolved_evasion = statistics.evasion();
    let attack = statistics.maybe_attack();
    let hero = statistics.maybe_hero();
    StatisticsPanelPresentation {
        hit_points,
        hit_points_regeneration,
        mana,
        mana_regeneration,
        attack,
        armor,
        defense_type,
        effective_hit_points,
        evasion: resolved_evasion,
        hero,
    }
}

impl Layer for StatisticsPanelPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for StatisticsPanelPresentation {
    type Model = StatisticsPanelModel;
}
