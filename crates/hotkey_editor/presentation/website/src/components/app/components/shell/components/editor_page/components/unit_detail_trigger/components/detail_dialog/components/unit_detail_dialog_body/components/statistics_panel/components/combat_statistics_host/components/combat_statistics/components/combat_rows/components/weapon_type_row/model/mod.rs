use super::view::WeaponTypeRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::combat::AttackType;

#[derive(Clone, PartialEq)]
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
