use super::view::UnitPositionConflictGridView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionConflictView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UnitPositionConflictGridModel {
    pub conflicts: Vec<UnitPositionConflictView>,
    pub unit_identity: ObjectIdentity,
}

impl From<&UnitPositionConflictGridView> for UnitPositionConflictGridModel {
    fn from(view: &UnitPositionConflictGridView) -> Self {
        let UnitPositionConflictGridView {
            conflicts,
            unit_identity,
        } = view.clone();
        Self {
            conflicts,
            unit_identity,
        }
    }
}

impl Layer for UnitPositionConflictGridModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionConflictGridModel {
    type View = UnitPositionConflictGridView;
}
