use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_combat::AttackType;

#[derive(Props, Clone, PartialEq)]
pub struct WeaponTypeRowView {
    pub value: AttackType,
}

impl Layer for WeaponTypeRowView {
    type Layer = PresentationLayer;
}

impl View for WeaponTypeRowView {}
