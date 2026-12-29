use super::view::AttackSpeedRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::attack::AttackSpeed;

#[derive(Clone, PartialEq)]
pub struct AttackSpeedRowModel {
    pub value: AttackSpeed,
}

impl From<&AttackSpeedRowView> for AttackSpeedRowModel {
    fn from(view: &AttackSpeedRowView) -> Self {
        let AttackSpeedRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for AttackSpeedRowModel {
    type Layer = PresentationLayer;
}

impl Model for AttackSpeedRowModel {
    type View = AttackSpeedRowView;
}
