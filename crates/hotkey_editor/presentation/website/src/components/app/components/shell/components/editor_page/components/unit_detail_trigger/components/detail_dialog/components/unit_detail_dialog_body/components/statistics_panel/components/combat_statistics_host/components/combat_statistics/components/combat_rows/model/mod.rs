use super::view::CombatRowsView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::combat::AttackType;
use hotkey_editor_application::statistics::attack::AttackRange;
use hotkey_editor_application::statistics::attack::AttackSpeed;
use hotkey_editor_application::statistics::damage::DamageRange;
use hotkey_editor_application::statistics::damage::DamageRate;

#[derive(Clone, PartialEq)]
pub struct CombatRowsModel {
    pub damage: DamageRange,
    pub range: AttackRange,
    pub speed: AttackSpeed,
    pub damage_rate: Option<DamageRate>,
    pub attack_type: AttackType,
}

impl From<&CombatRowsView> for CombatRowsModel {
    fn from(view: &CombatRowsView) -> Self {
        let CombatRowsView {
            damage,
            range,
            speed,
            damage_rate,
            attack_type,
        } = view.clone();
        Self {
            damage,
            range,
            speed,
            damage_rate,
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
