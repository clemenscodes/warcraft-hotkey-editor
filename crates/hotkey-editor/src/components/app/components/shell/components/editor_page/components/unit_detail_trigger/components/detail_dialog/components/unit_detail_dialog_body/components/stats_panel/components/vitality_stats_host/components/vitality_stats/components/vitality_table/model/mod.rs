use super::view::VitalityTableView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;
use warcraft_core_statistics::Mana;
use warcraft_core_statistics::ManaRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct VitalityTableModel {
    pub hit_points: HitPoints,
    pub hit_points_regen: HitPointRegeneration,
    pub mana: Mana,
    pub mana_regen: ManaRegeneration,
}

impl From<&VitalityTableView> for VitalityTableModel {
    fn from(view: &VitalityTableView) -> Self {
        let VitalityTableView {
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

impl Layer for VitalityTableModel {
    type Layer = PresentationLayer;
}

impl Model for VitalityTableModel {
    type View = VitalityTableView;
}
