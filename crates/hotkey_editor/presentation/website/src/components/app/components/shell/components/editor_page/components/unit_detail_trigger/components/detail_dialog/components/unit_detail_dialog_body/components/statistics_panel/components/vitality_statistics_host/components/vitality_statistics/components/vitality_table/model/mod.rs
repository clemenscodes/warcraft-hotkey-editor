use super::view::VitalityTableView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;
use warcraft_core_statistics::Mana;
use warcraft_core_statistics::ManaRegeneration;

#[derive(Clone, PartialEq)]
pub struct VitalityTableModel {
    pub hit_points: HitPoints,
    pub hit_points_regeneration: HitPointRegeneration,
    pub mana: Mana,
    pub mana_regeneration: ManaRegeneration,
}

impl From<&VitalityTableView> for VitalityTableModel {
    fn from(view: &VitalityTableView) -> Self {
        let VitalityTableView {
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

impl Layer for VitalityTableModel {
    type Layer = PresentationLayer;
}

impl Model for VitalityTableModel {
    type View = VitalityTableView;
}
