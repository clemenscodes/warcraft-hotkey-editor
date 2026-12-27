use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionConflictView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct UnitPositionConflictGridView {
    pub conflicts: Vec<UnitPositionConflictView>,
    pub unit_id: WarcraftObjectId,
}

impl Layer for UnitPositionConflictGridView {
    type Layer = PresentationLayer;
}

impl View for UnitPositionConflictGridView {}
