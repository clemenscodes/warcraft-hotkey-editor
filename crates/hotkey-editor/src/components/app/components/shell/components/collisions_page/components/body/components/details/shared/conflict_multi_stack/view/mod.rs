use super::super::conflict_card_model::ConflictAbilityData;
use super::super::conflict_marker::ConflictMarker;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ConflictMultiStackView {
    pub(crate) abilities: Vec<ConflictAbilityData>,
    pub marker: ConflictMarker,
}

impl Layer for ConflictMultiStackView {
    type Layer = PresentationLayer;
}

impl View for ConflictMultiStackView {}
