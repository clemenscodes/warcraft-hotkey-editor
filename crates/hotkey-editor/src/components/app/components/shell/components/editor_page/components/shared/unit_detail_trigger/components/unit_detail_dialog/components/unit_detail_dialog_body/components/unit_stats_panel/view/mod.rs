use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::Evasion;
use warcraft_api::{HeroAttributes, UnitCombat};

#[derive(Clone, PartialEq)]
pub struct UnitStatsPanelView {
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub evasion: Evasion,
}

impl Layer for UnitStatsPanelView {
    type Layer = PresentationLayer;
}

impl View for UnitStatsPanelView {}
