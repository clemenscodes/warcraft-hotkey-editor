use super::view::MatchupRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct MatchupRowModel {
    pub defense_type: DefenseType,
}

impl From<&MatchupRowView> for MatchupRowModel {
    fn from(view: &MatchupRowView) -> Self {
        let MatchupRowView { defense_type } = view.clone();
        Self { defense_type }
    }
}

impl Layer for MatchupRowModel {
    type Layer = PresentationLayer;
}

impl Model for MatchupRowModel {
    type View = MatchupRowView;
}
