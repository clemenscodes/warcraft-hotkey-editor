use super::super::clash_marker::ClashMarker;
use super::super::conflict_card_model::ConflictAbilityData;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MultipleStackView {
    pub(crate) abilities: Vec<ConflictAbilityData>,
    pub marker: ClashMarker,
}

impl Layer for MultipleStackView {
    type Layer = PresentationLayer;
}

impl View for MultipleStackView {}
