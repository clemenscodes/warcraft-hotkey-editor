use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::Evasion;
use warcraft_core_unit::HeroAttributes;
use warcraft_core_unit::UnitCombat;

#[derive(Props, Clone, PartialEq)]
pub struct StatisticsPanelView {
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub evasion: Evasion,
}

impl Layer for StatisticsPanelView {
    type Layer = PresentationLayer;
}

impl View for StatisticsPanelView {}
