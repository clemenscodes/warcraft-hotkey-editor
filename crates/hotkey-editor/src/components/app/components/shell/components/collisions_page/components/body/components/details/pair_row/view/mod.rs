use super::state::AbilityPair;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PairRowView {
    pub pair: Option<AbilityPair>,
}

impl Layer for PairRowView {
    type Layer = PresentationLayer;
}

impl View for PairRowView {}
