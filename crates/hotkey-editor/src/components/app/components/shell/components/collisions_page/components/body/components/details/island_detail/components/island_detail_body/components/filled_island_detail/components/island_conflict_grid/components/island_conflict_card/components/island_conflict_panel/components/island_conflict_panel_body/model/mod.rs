use super::view::{IslandConflictCardData, IslandConflictPanelBodyView};
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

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
