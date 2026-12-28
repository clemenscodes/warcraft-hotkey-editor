use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_combat::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct MatchupRowView {
    pub defense_type: DefenseType,
}

impl Layer for MatchupRowView {
    type Layer = PresentationLayer;
}

impl View for MatchupRowView {}
