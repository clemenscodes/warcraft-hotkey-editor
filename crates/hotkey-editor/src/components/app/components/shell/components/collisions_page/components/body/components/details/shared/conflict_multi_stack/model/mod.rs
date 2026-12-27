use super::super::conflict_card_model::ConflictAbilityData;
use super::super::conflict_marker::ConflictMarker;
use super::view::ConflictMultiStackView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictMultiStackModel {
    pub(crate) abilities: Vec<ConflictAbilityData>,
    pub marker: ConflictMarker,
}

impl From<&ConflictMultiStackView> for ConflictMultiStackModel {
    fn from(view: &ConflictMultiStackView) -> Self {
        let ConflictMultiStackView { abilities, marker } = view.clone();
        Self { abilities, marker }
    }
}

impl Layer for ConflictMultiStackModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictMultiStackModel {
    type View = ConflictMultiStackView;
}
