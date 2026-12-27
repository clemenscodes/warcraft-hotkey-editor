use super::view::DefenseMatchupRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseMatchupRowModel {
    pub defense_type: DefenseType,
}

impl From<&DefenseMatchupRowView> for DefenseMatchupRowModel {
    fn from(view: &DefenseMatchupRowView) -> Self {
        let DefenseMatchupRowView { defense_type } = view.clone();
        Self { defense_type }
    }
}

impl Layer for DefenseMatchupRowModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseMatchupRowModel {
    type View = DefenseMatchupRowView;
}
