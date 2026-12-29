use super::view::DefenseTypeRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::combat::DefenseType;

#[derive(Clone, PartialEq)]
pub struct DefenseTypeRowModel {
    pub value: DefenseType,
}

impl From<&DefenseTypeRowView> for DefenseTypeRowModel {
    fn from(view: &DefenseTypeRowView) -> Self {
        let DefenseTypeRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for DefenseTypeRowModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseTypeRowModel {
    type View = DefenseTypeRowView;
}
