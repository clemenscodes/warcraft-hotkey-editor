use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::Mana;
use warcraft_core_statistics::ManaRegeneration;

#[derive(Clone, PartialEq)]
pub struct ManaRowView {
    pub value: Mana,
    pub regen: ManaRegeneration,
}

impl Layer for ManaRowView {
    type Layer = PresentationLayer;
}

impl View for ManaRowView {}
