use super::view::VitalityStatisticsHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::HitPoints;
use hotkey_editor_application::statistics::Mana;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;
use hotkey_editor_application::statistics::regeneration::ManaRegeneration;

#[derive(Clone, PartialEq)]
pub struct VitalityStatisticsHostModel {
    pub hit_points: HitPoints,
    pub hit_points_regeneration: HitPointRegeneration,
    pub mana: Mana,
    pub mana_regeneration: ManaRegeneration,
}

impl From<&VitalityStatisticsHostView> for VitalityStatisticsHostModel {
    fn from(view: &VitalityStatisticsHostView) -> Self {
        let VitalityStatisticsHostView {
            hit_points,
            hit_points_regeneration,
            mana,
            mana_regeneration,
        } = view.clone();
        Self {
            hit_points,
            hit_points_regeneration,
            mana,
            mana_regeneration,
        }
    }
}

impl Layer for VitalityStatisticsHostModel {
    type Layer = PresentationLayer;
}

impl Model for VitalityStatisticsHostModel {
    type View = VitalityStatisticsHostView;
}
