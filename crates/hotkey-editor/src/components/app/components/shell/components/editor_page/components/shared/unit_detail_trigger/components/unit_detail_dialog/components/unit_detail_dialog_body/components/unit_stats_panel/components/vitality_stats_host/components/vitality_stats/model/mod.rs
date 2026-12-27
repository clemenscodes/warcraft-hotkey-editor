use super::view::VitalityStatsView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::{HitPoints, HitPointsRegen, Mana, ManaRegen};

#[derive(Props, Clone, PartialEq)]
pub struct VitalityStatsModel {
    pub hit_points: HitPoints,
    pub hit_points_regen: HitPointsRegen,
    pub mana: Mana,
    pub mana_regen: ManaRegen,
}

impl From<&VitalityStatsView> for VitalityStatsModel {
    fn from(view: &VitalityStatsView) -> Self {
        let VitalityStatsView {
            hit_points,
            hit_points_regen,
            mana,
            mana_regen,
        } = view.clone();
        Self {
            hit_points,
            hit_points_regen,
            mana,
            mana_regen,
        }
    }
}

impl Layer for VitalityStatsModel {
    type Layer = PresentationLayer;
}

impl Model for VitalityStatsModel {
    type View = VitalityStatsView;
}
