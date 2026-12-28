use super::view::UnitPositionConflictCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionConflictView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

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
