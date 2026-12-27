use super::view::DamageMatchupRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::AttackType;

#[derive(Props, Clone, PartialEq)]
pub struct DamageMatchupRowModel {
    pub attack_type: AttackType,
}

impl From<&DamageMatchupRowView> for DamageMatchupRowModel {
    fn from(view: &DamageMatchupRowView) -> Self {
        let DamageMatchupRowView { attack_type } = view.clone();
        Self { attack_type }
    }
}

impl Layer for DamageMatchupRowModel {
    type Layer = PresentationLayer;
}

impl Model for DamageMatchupRowModel {
    type View = DamageMatchupRowView;
}
