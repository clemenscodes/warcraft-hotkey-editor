use super::state::AbilityPair;
use super::view::ConflictPairRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictPairRowModel {
    pub pair: Option<AbilityPair>,
}

impl From<&ConflictPairRowView> for ConflictPairRowModel {
    fn from(view: &ConflictPairRowView) -> Self {
        let ConflictPairRowView { pair } = view.clone();
        Self { pair }
    }
}

impl Layer for ConflictPairRowModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictPairRowModel {
    type View = ConflictPairRowView;
}
