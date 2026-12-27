use super::super::clash_marker::ClashMarker;
use super::super::conflict_card_model::ConflictAbilityData;
use super::view::MultipleStackView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MultipleStackModel {
    pub(crate) abilities: Vec<ConflictAbilityData>,
    pub marker: ClashMarker,
}

impl From<&MultipleStackView> for MultipleStackModel {
    fn from(view: &MultipleStackView) -> Self {
        let MultipleStackView { abilities, marker } = view.clone();
        Self { abilities, marker }
    }
}

impl Layer for MultipleStackModel {
    type Layer = PresentationLayer;
}

impl Model for MultipleStackModel {
    type View = MultipleStackView;
}
