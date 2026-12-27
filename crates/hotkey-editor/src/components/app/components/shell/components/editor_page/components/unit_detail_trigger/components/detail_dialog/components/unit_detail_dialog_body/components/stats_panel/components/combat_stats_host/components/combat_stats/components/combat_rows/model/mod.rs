use super::view::CombatRowsView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::AttackType;
use warcraft_core_statistics::AttackRange;
use warcraft_core_statistics::AttackSpeed;
use warcraft_core_statistics::DamageRange;
use warcraft_core_statistics::DamageRate;

#[derive(Props, Clone, PartialEq)]
pub struct CombatRowsModel {
    pub damage: DamageRange,
    pub range: AttackRange,
    pub speed: AttackSpeed,
    pub damage_per_second: Option<DamageRate>,
    pub attack_type: AttackType,
}

impl From<&CombatRowsView> for CombatRowsModel {
    fn from(view: &CombatRowsView) -> Self {
        let CombatRowsView {
            damage,
            range,
            speed,
            damage_per_second,
            attack_type,
        } = view.clone();
        Self {
            damage,
            range,
            speed,
            damage_per_second,
            attack_type,
        }
    }
}

impl Layer for CombatRowsModel {
    type Layer = PresentationLayer;
}

impl Model for CombatRowsModel {
    type View = CombatRowsView;
}
