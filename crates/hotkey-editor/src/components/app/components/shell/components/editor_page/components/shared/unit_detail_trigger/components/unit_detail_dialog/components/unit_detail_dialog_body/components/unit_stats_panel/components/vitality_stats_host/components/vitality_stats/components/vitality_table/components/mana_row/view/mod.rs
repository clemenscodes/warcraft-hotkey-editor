use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::{Mana, ManaRegen};

#[derive(Clone, PartialEq)]
pub struct ManaRowView {
    pub value: Mana,
    pub regen: ManaRegen,
}

impl Layer for ManaRowView {
    type Layer = PresentationLayer;
}

impl View for ManaRowView {}
