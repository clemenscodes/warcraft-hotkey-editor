use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct ConflictObjectIdView {
    pub object_id: WarcraftObjectId,
}

impl Layer for ConflictObjectIdView {
    type Layer = PresentationLayer;
}

impl View for ConflictObjectIdView {}
