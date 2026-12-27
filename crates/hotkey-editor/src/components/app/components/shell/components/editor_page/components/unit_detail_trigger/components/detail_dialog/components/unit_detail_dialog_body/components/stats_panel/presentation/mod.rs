use super::model::StatsPanelModel;
use crate::services::editor_state::context::use_editor_state;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use warcraft_api::DefenseType;
use warcraft_api::{
    ArmorFigure as Armor, AttackStatistics, EffectiveHitPoints, Evasion, HeroStatistics, HitPoints,
    HitPointsRegen, Mana, ManaRegen, UnitStatistics,
};

pub(super) struct StatsPanelPresentation {
    pub(super) hit_points: HitPoints,
    pub(super) hit_points_regen: HitPointsRegen,
    pub(super) mana: Mana,
    pub(super) mana_regen: ManaRegen,
    pub(super) attack: Option<AttackStatistics>,
    pub(super) armor: Armor,
    pub(super) defense_type: DefenseType,
    pub(super) effective_hit_points: EffectiveHitPoints,
    pub(super) evasion: Evasion,
    pub(super) hero: Option<HeroStatistics>,
}

pub(super) fn use_stats_panel(props: &StatsPanelModel) -> StatsPanelPresentation {
    let unit_combat = props.combat;
    let hero_attributes = props.hero_attributes;
    let selected_hero_level = use_editor_state().selected_hero_level();
    let evasion = props.evasion;
    let current_level = if hero_attributes.is_some() {
        selected_hero_level()
    } else {
        1
    };
    let evasion_chance = evasion.chance();
    let hero_attributes_reference = hero_attributes.as_ref();
    let statistics = UnitStatistics::compute(
        &unit_combat,
        hero_attributes_reference,
        current_level,
        evasion_chance,
    );
    let hit_points = statistics.hit_points();
    let hit_points_regen = statistics.hit_points_regen();
    let mana = statistics.mana();
    let mana_regen = statistics.mana_regen();
    let armor = statistics.armor();
    let defense_type = statistics.defense_type();
    let effective_hit_points = statistics.effective_hit_points();
    let resolved_evasion = statistics.evasion();
    let attack = statistics.attack();
    let hero = statistics.hero();
    StatsPanelPresentation {
        hit_points,
        hit_points_regen,
        mana,
        mana_regen,
        attack,
        armor,
        defense_type,
        effective_hit_points,
        evasion: resolved_evasion,
        hero,
    }
}

impl Layer for StatsPanelPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for StatsPanelPresentation {
    type Model = StatsPanelModel;
}
