use super::view::HitDamageRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::damage::DamageRange;

#[derive(Clone, PartialEq)]
pub struct HitDamageRowModel {
    pub value: DamageRange,
}

impl From<&HitDamageRowView> for HitDamageRowModel {
    fn from(view: &HitDamageRowView) -> Self {
        let HitDamageRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for HitDamageRowModel {
    type Layer = PresentationLayer;
}

impl Model for HitDamageRowModel {
    type View = HitDamageRowView;
}
