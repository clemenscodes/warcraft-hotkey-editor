use super::view::{IslandConflictCardData, IslandConflictPanelBodyView};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
