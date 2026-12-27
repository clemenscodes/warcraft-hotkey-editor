use super::view::VitalityStatsHostView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;
use warcraft_core_statistics::Mana;
use warcraft_core_statistics::ManaRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct VitalityStatsHostModel {
    pub hit_points: HitPoints,
    pub hit_points_regen: HitPointRegeneration,
    pub mana: Mana,
    pub mana_regen: ManaRegeneration,
}

impl From<&VitalityStatsHostView> for VitalityStatsHostModel {
    fn from(view: &VitalityStatsHostView) -> Self {
        let VitalityStatsHostView {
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

impl Layer for VitalityStatsHostModel {
    type Layer = PresentationLayer;
}

impl Model for VitalityStatsHostModel {
    type View = VitalityStatsHostView;
}
