use super::view::StatsPanelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_api::Evasion;
use warcraft_api::{HeroAttributes, UnitCombat};

#[derive(Props, Clone, PartialEq)]
pub struct StatsPanelModel {
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub evasion: Evasion,
}

impl From<&StatsPanelView> for StatsPanelModel {
    fn from(view: &StatsPanelView) -> Self {
        let StatsPanelView {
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

impl Layer for StatsPanelModel {
    type Layer = PresentationLayer;
}

impl Model for StatsPanelModel {
    type View = StatsPanelView;
}
