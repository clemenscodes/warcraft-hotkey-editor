use super::view::{IslandConflictCardData, IslandConflictPanelBodyView};
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictPanelBodyModel {
    pub(crate) cards: Vec<IslandConflictCardData>,
}

impl From<&IslandConflictPanelBodyView> for IslandConflictPanelBodyModel {
    fn from(view: &IslandConflictPanelBodyView) -> Self {
        let IslandConflictPanelBodyView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for IslandConflictPanelBodyModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictPanelBodyModel {
    type View = IslandConflictPanelBodyView;
}

impl ddd::Layered for IslandConflictPanelBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for IslandConflictPanelBodyModel {
    type View = IslandConflictPanelBodyView;
}
