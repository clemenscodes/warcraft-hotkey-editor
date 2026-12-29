use super::view::DamageMatchupRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::combat::AttackType;

#[derive(Clone, PartialEq)]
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
