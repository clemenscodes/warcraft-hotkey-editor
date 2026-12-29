use super::view::ManaRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::Mana;
use hotkey_editor_application::statistics::regeneration::ManaRegeneration;

#[derive(Clone, PartialEq)]
pub struct ManaRowModel {
    pub value: Mana,
    pub regeneration: ManaRegeneration,
}

impl From<&ManaRowView> for ManaRowModel {
    fn from(view: &ManaRowView) -> Self {
        let ManaRowView {
            value,
            regeneration,
        } = view.clone();
        Self {
            value,
            regeneration,
        }
    }
}

impl Layer for ManaRowModel {
    type Layer = PresentationLayer;
}

impl Model for ManaRowModel {
    type View = ManaRowView;
}
