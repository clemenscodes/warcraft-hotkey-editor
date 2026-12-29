use super::view::UnitPositionConflictCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionConflictView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UnitPositionConflictCardModel {
    pub conflict: UnitPositionConflictView,
    pub unit_identity: ObjectIdentity,
}

impl From<&UnitPositionConflictCardView> for UnitPositionConflictCardModel {
    fn from(view: &UnitPositionConflictCardView) -> Self {
        let UnitPositionConflictCardView {
            conflict,
            unit_identity,
        } = view.clone();
        Self {
            conflict,
            unit_identity,
        }
    }
}

impl Layer for UnitPositionConflictCardModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionConflictCardModel {
    type View = UnitPositionConflictCardView;
}
