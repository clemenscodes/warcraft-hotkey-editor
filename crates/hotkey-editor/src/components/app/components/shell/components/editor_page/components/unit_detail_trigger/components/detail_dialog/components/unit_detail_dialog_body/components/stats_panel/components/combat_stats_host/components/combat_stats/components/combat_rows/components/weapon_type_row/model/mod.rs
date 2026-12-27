use super::view::WeaponTypeRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::AttackType;

#[derive(Props, Clone, PartialEq)]
pub struct WeaponTypeRowModel {
    pub value: AttackType,
}

impl From<&WeaponTypeRowView> for WeaponTypeRowModel {
    fn from(view: &WeaponTypeRowView) -> Self {
        let WeaponTypeRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for WeaponTypeRowModel {
    type Layer = PresentationLayer;
}

impl Model for WeaponTypeRowModel {
    type View = WeaponTypeRowView;
}
