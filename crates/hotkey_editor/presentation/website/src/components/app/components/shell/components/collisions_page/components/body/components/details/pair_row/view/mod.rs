use super::state::AbilityPair;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct PairRowView {
    pub pair: Option<AbilityPair>,
}

impl Layer for PairRowView {
    type Layer = PresentationLayer;
}

impl View for PairRowView {}
