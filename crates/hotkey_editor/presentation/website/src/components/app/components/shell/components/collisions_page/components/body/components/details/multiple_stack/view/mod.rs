use super::super::clash_marker::ClashMarker;
use super::super::outline::ConflictAbilityData;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MultipleStackView {
    pub(crate) abilities: Vec<ConflictAbilityData>,
    pub marker: ClashMarker,
}

impl Layer for MultipleStackView {
    type Layer = PresentationLayer;
}

impl View for MultipleStackView {}
