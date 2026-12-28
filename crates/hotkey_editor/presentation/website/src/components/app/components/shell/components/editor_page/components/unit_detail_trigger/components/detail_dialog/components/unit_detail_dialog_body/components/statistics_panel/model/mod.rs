use super::view::StatisticsPanelView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::Evasion;
use warcraft_core_unit::HeroAttributes;
use warcraft_core_unit::UnitCombat;

#[derive(Clone, PartialEq)]
pub struct StatisticsPanelModel {
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub evasion: Evasion,
}

impl From<&StatisticsPanelView> for StatisticsPanelModel {
    fn from(view: &StatisticsPanelView) -> Self {
        let StatisticsPanelView {
            combat,
            hero_attributes,
            evasion,
        } = view.clone();
        Self {
            combat,
            hero_attributes,
            evasion,
        }
    }
}

impl Layer for StatisticsPanelModel {
    type Layer = PresentationLayer;
}

impl Model for StatisticsPanelModel {
    type View = StatisticsPanelView;
}
