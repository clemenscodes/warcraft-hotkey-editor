use super::view::ConflictUnitNameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictUnitNameModel {
    #[props(into)]
    pub text: String,
}

impl From<&ConflictUnitNameView> for ConflictUnitNameModel {
    fn from(view: &ConflictUnitNameView) -> Self {
        let ConflictUnitNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ConflictUnitNameModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictUnitNameModel {
    type View = ConflictUnitNameView;
}
