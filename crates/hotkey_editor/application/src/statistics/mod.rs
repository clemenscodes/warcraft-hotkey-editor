mod armor;
pub mod attack;
pub mod damage;
mod effective_hit_points;
mod evasion;
mod gain;
pub mod hero;
mod hit_points;
mod mana;
pub mod regeneration;

pub use armor::ArmorFigure;
pub use effective_hit_points::EffectiveHitPoints;
pub use evasion::Evasion;
pub use gain::Gain;
pub use hit_points::HitPoints;
pub use mana::Mana;

use crate::combat::DefenseType;
use attack::AttackStatistics;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use hero::HeroStatistics;
use regeneration::{HitPointRegeneration, ManaRegeneration};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct UnitStatistics {
    pub hit_points: HitPoints,
    pub hit_point_regeneration: HitPointRegeneration,
    pub mana: Mana,
    pub mana_regeneration: ManaRegeneration,
    pub armor: ArmorFigure,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
    pub attack: Option<AttackStatistics>,
    pub hero: Option<HeroStatistics>,
}

impl Layer for UnitStatistics {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitStatistics {}
