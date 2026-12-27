use super::view::UnitPositionConflictGridView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionConflictView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionConflictGridModel {
    pub conflicts: Vec<UnitPositionConflictView>,
    pub unit_id: ObjectIdentity,
}

impl From<&UnitPositionConflictGridView> for UnitPositionConflictGridModel {
    fn from(view: &UnitPositionConflictGridView) -> Self {
        let UnitPositionConflictGridView { conflicts, unit_id } = view.clone();
        Self { conflicts, unit_id }
    }
}

impl Layer for UnitPositionConflictGridModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionConflictGridModel {
    type View = UnitPositionConflictGridView;
}
